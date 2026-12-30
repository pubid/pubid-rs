//! The NIST identifier model: the components, the class family, the human
//! renders, the canonical hash and the URN.
//!
//! Port of the gem's `lib/pubid/nist/identifiers/*` + `components/*` +
//! `urn_generator.rb` (pubid-ts `flavors/nist/model.ts` is the mirror).
//! One struct carries every class's attributes; the kind decides which
//! ones serialize, how the human renders and which URN segments emit.
//!
//! Two shapes are load-bearing and easy to lose:
//!
//! - **a present-but-empty supplement is not an absent one.** The bare
//!   `sup` marker (`NBS RPT 9350sup`) is a [`NistSupplement`] with every
//!   field unset: it renders `sup` and emits no URN segment, while an
//!   absent supplement emits the URN's trailing `supp` and renders
//!   nothing. The canonical hash omits both (the base `to_hash` drops an
//!   empty component), so the distinction lives only in a parsed
//!   identifier — exactly as in the reference.
//! - **the number-less historical series.** `NBS CSM v6n1`, `NBS.CIRC.e2`
//!   and friends carry no `number`; the renderers read `number` to decide
//!   whether the edition glues (`800-53r5`) or takes a separator
//!   (`NBS.CIRC.e2`), so filling it would corrupt `to_human` (the gem's
//!   `nist-numberless-historical-series` hand-off records the same trap).

use serde_json::{Map, Value};

use super::re;

use crate::error::Result;

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

/// The series / subseries code (`Components::Code`): a bare value, flat on
/// the wire.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistCode {
    /// The code value (`SP`, `800`, `NWIRP GCR`).
    pub value: String,
}

impl NistCode {
    /// A code over `value`.
    pub fn new(value: impl Into<String>) -> Self {
        NistCode {
            value: value.into(),
        }
    }
}

/// The part component (`Components::Part`): `pt1` (part), `n1` (issue) or a
/// bare letter suffix.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistPart {
    /// The notation: `pt`, `n` or `""` (a letter suffix).
    pub kind: String,
    /// The part number or letter.
    pub value: String,
}

impl NistPart {
    /// A part over a notation and a value.
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        NistPart {
            kind: kind.into(),
            value: value.into(),
        }
    }

    /// `Part#to_s`: `pt1`, `n1`, or the bare letter for the type-less face.
    /// A `nil`/unknown type falls back to the `n` notation (the CSM issue
    /// face), as the reference does.
    pub fn render(&self) -> String {
        match self.kind.as_str() {
            "pt" => format!("pt{}", self.value),
            "n" => format!("n{}", self.value),
            "" => self.value.clone(),
            _ => format!("n{}", self.value),
        }
    }

    /// `Part#to_s(:n_notation)`: the notation overrides the type.
    pub fn render_n(&self) -> String {
        format!("n{}", self.value)
    }

    /// The wire shape: `{value}` for the letter-suffix face, `{type, value}`
    /// otherwise.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        if !self.kind.is_empty() {
            object.insert("type".to_string(), Value::String(self.kind.clone()));
        }
        object.insert("value".to_string(), Value::String(self.value.clone()));
        Value::Object(object)
    }

    /// Read a wire `part` hash. A hash with no `type` is the letter-suffix
    /// face (the gem's `normalize_deserialized_shapes`).
    pub fn from_hash(hash: &Value) -> Option<Self> {
        let object = hash.as_object()?;
        let value = object.get("value").and_then(Value::as_str)?;
        Some(NistPart {
            kind: object
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            value: value.to_string(),
        })
    }
}

/// The edition component (`Components::Edition`): `<type><id>` plus an
/// additional text and the spelling-only original prefix.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistEdition {
    /// `-` (historical), `e` (edition) or `r` (revision).
    pub kind: String,
    /// The edition id (a number or a year).
    pub id: String,
    /// The text after `rev`, without the prefix.
    pub additional_text: String,
    /// The prefix the input spelled (`Rev. `, ` r`); render-only.
    pub original_prefix: String,
}

impl NistEdition {
    /// An edition over a type and an id.
    pub fn new(kind: impl Into<String>, id: impl Into<String>) -> Self {
        NistEdition {
            kind: kind.into(),
            id: id.into(),
            additional_text: String::new(),
            original_prefix: String::new(),
        }
    }

    /// Attach an additional text.
    pub fn with_additional_text(mut self, text: impl Into<String>) -> Self {
        self.additional_text = text.into();
        self
    }

    /// Attach an original prefix.
    pub fn with_original_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.original_prefix = prefix.into();
        self
    }

    /// Whether every field is empty (the reference's empty component, which
    /// the canonical hash drops).
    pub fn is_empty(&self) -> bool {
        self.kind.is_empty()
            && self.id.is_empty()
            && self.additional_text.is_empty()
            && self.original_prefix.is_empty()
    }

    /// `Edition#build_short_format` (`to_s(:short)` / `to_s(:mr)`).
    pub fn render(&self) -> String {
        // A revision keeps the prefix the input spelled.
        if self.kind == "r" && !self.original_prefix.is_empty() {
            let mut result = format!("{}{}", self.original_prefix, self.id);
            if !self.additional_text.is_empty() {
                result.push_str(&attached_additional_text(&self.additional_text));
            }
            return result;
        }

        // A dash-year edition keeps its dash (`NBS HB 130-1979`).
        if self.kind == "e" && self.original_prefix == "-" && is_four_digits(&self.id) {
            return format!("-{}", self.id);
        }

        let mut result = format!("{}{}", self.kind, self.id);
        if !self.additional_text.is_empty() {
            // A historical edition's month+year renders without the dot
            // (`-April1909`, never `-.April1909`).
            if self.kind == "-"
                && month_year_text(&self.additional_text)
                && self
                    .additional_text
                    .chars()
                    .next()
                    .is_some_and(char::is_uppercase)
            {
                result = format!("-{}", self.additional_text);
            } else {
                result.push_str(&attached_additional_text(&self.additional_text));
            }
        }
        result
    }

    /// The wire shape: the set fields, the original prefix included.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        if !self.kind.is_empty() {
            object.insert("type".to_string(), Value::String(self.kind.clone()));
        }
        if !self.id.is_empty() {
            object.insert("id".to_string(), Value::String(self.id.clone()));
        }
        if !self.additional_text.is_empty() {
            object.insert(
                "additional_text".to_string(),
                Value::String(self.additional_text.clone()),
            );
        }
        if !self.original_prefix.is_empty() {
            object.insert(
                "original_prefix".to_string(),
                Value::String(self.original_prefix.clone()),
            );
        }
        Value::Object(object)
    }

    /// Read a wire `edition` hash.
    pub fn from_hash(hash: &Value) -> Option<Self> {
        let object = hash.as_object()?;
        let field = |name: &str| {
            object
                .get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Some(NistEdition {
            kind: field("type"),
            id: field("id"),
            additional_text: field("additional_text"),
            original_prefix: field("original_prefix"),
        })
    }
}

/// The additional text as it attaches to a rendered edition: a single
/// letter rides uppercase (`r5A`), an attached revision marker rides as-is
/// (`e2001r3`), everything else takes the dot (`e2.June1908`).
fn attached_additional_text(text: &str) -> String {
    if text.chars().count() == 1 && text.chars().all(|c| c.is_ascii_alphabetic()) {
        text.to_uppercase()
    } else if text.starts_with('r') && text[1..].chars().all(|c| c.is_ascii_digit()) {
        text.to_string()
    } else {
        format!(".{text}")
    }
}

/// Whether the text is a month name followed by a four-digit year.
fn month_year_text(text: &str) -> bool {
    let digits = text.chars().filter(|c| c.is_ascii_digit()).count();
    let letters = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
    digits == 4 && (3..=9).contains(&letters) && text.len() == digits + letters
}

/// Whether the text is exactly four ASCII digits.
fn is_four_digits(text: &str) -> bool {
    text.len() == 4 && text.chars().all(|c| c.is_ascii_digit())
}

/// Whether the text is a year the supplement parser accepts
/// (`18xx`/`19xx`/`20xx`).
fn is_year(text: &str) -> bool {
    is_four_digits(text)
        && (text.starts_with("18") || text.starts_with("19") || text.starts_with("20"))
}

/// The update component (`Components::Update`): `/Upd1-202102` (the slash
/// face) or `-upd1` (the dash face).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistUpdate {
    /// The update number.
    pub number: String,
    /// The update year (four digits, sometimes fused with a month).
    pub year: String,
    /// The update month (two digits).
    pub month: String,
    /// `dash` for the `-upd` spelling, `slash` for `/Upd`.
    pub prefix: String,
}

impl NistUpdate {
    /// An update over the set fields.
    pub fn new(number: impl Into<String>, year: impl Into<String>, prefix: &str) -> Self {
        NistUpdate {
            number: number.into(),
            year: year.into(),
            month: String::new(),
            prefix: prefix.to_string(),
        }
    }

    /// Attach a month.
    pub fn with_month(mut self, month: impl Into<String>) -> Self {
        self.month = month.into();
        self
    }

    /// Whether the update carries nothing at all (`Update#to_s` renders the
    /// empty string for it outside the MR face).
    pub fn is_empty(&self) -> bool {
        self.number.is_empty() && self.year.is_empty() && self.month.is_empty()
    }

    /// `Update#to_s`: `mr` renders the dash face even without a number.
    pub fn render(&self, mr: bool) -> String {
        if mr && self.number.is_empty() && self.year.is_empty() {
            return "-upd".to_string();
        }
        if self.number.is_empty() {
            return String::new();
        }
        let year_month = self.year_month();
        // The dash prefix (`-upd`) is the spelled form and the MR face; the
        // slash (`/Upd`) is the short face of a parsed `/Upd`.
        let head = if self.prefix == "dash" || mr {
            "-upd"
        } else {
            "/Upd"
        };
        if year_month.is_empty() {
            format!("{head}{}", self.number)
        } else {
            format!("{head}{}-{}", self.number, year_month)
        }
    }

    fn year_month(&self) -> String {
        if self.year.is_empty() {
            String::new()
        } else if self.month.is_empty() {
            self.year.clone()
        } else {
            format!("{}{:0>2}", self.year, self.month)
        }
    }

    /// The wire shape: the set fields (a `nil` month is absent, never `""`).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        if !self.number.is_empty() {
            object.insert("number".to_string(), Value::String(self.number.clone()));
        }
        if !self.year.is_empty() {
            object.insert("year".to_string(), Value::String(self.year.clone()));
        }
        if !self.month.is_empty() {
            object.insert("month".to_string(), Value::String(self.month.clone()));
        }
        if !self.prefix.is_empty() {
            object.insert("prefix".to_string(), Value::String(self.prefix.clone()));
        }
        Value::Object(object)
    }

    /// Read a wire `update` / `update_component` hash.
    pub fn from_hash(hash: &Value) -> Option<Self> {
        let object = hash.as_object()?;
        let field = |name: &str| {
            object
                .get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Some(NistUpdate {
            number: field("number"),
            year: field("year"),
            month: field("month"),
            prefix: field("prefix"),
        })
    }
}

/// The supplement component (`Components::Supplement`): a number, a year, a
/// month+year, a date range, a revision marker or a letter suffix.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistSupplement {
    /// The supplement number (`sup2`).
    pub number: String,
    /// The year (`sup1925`); a range's start year.
    pub year: String,
    /// The month (`supJan1924`); a range's start month.
    pub month: String,
    /// A range's end month.
    pub month_end: String,
    /// A range's end year.
    pub year_end: String,
    /// The `suprev` marker.
    pub has_revision: bool,
    /// A letter suffix (`supA`).
    pub suffix: String,
}

impl NistSupplement {
    /// `Supplement.from_raw`: a flat supplement string plus the revision
    /// flag, as the builder accumulates them.
    pub fn from_raw(value: &str, has_revision: bool) -> Self {
        let mut supplement = NistSupplement::default();
        if has_revision {
            supplement.has_revision = true;
        } else if value.is_empty() {
            // The bare marker: present, but with no isolated parts.
        } else if let Some((month, year)) = split_month_year(value) {
            supplement.month = month;
            supplement.year = year;
        } else if is_year(value) {
            supplement.year = value.to_string();
        } else if value.chars().all(|c| c.is_ascii_digit()) && !value.is_empty() {
            supplement.number = value.to_string();
        } else {
            supplement.suffix = value.to_string();
        }
        supplement
    }

    /// Whether the supplement is a date range (a range is marked by its END;
    /// the start reuses the month/year).
    pub fn is_range(&self) -> bool {
        !self.year.is_empty() && !self.year_end.is_empty()
    }

    /// Whether every field is unset (the bare `sup` marker).
    pub fn is_bare(&self) -> bool {
        self.number.is_empty()
            && self.year.is_empty()
            && self.month.is_empty()
            && self.month_end.is_empty()
            && self.year_end.is_empty()
            && !self.has_revision
            && self.suffix.is_empty()
    }

    /// `Supplement#value_string`: the text after the `sup` marker for the
    /// simple forms; empty for a range, a revision or the bare marker.
    pub fn value_string(&self) -> String {
        if self.has_revision || self.is_range() {
            return String::new();
        }
        if !self.suffix.is_empty() {
            return self.suffix.clone();
        }
        if !self.month.is_empty() && !self.year.is_empty() {
            return format!("{}{}", self.month, self.year);
        }
        if !self.number.is_empty() && !self.year.is_empty() {
            return format!("{}/{}", self.number, self.year);
        }
        if !self.year.is_empty() {
            return self.year.clone();
        }
        if !self.number.is_empty() {
            return self.number.clone();
        }
        String::new()
    }

    /// `Supplement#build_short_format`.
    pub fn render(&self) -> String {
        if self.is_bare() {
            return String::new();
        }
        if self.has_revision {
            return "suprev".to_string();
        }
        if !self.suffix.is_empty() {
            return format!("sup{}", self.suffix);
        }
        if self.is_range() {
            return format!(
                "sup{}{}-{}{}",
                self.month, self.year, self.month_end, self.year_end
            );
        }
        if !self.month.is_empty() && !self.year.is_empty() {
            return format!("sup{}{}", self.month, self.year);
        }
        if !self.number.is_empty() && !self.year.is_empty() {
            return format!("sup{}/{}", self.number, self.year);
        }
        if !self.year.is_empty() {
            return format!("sup{}", self.year);
        }
        if !self.number.is_empty() {
            return format!("sup{}", self.number);
        }
        String::new()
    }

    /// The wire shape: `None` for the bare marker (the canonical hash drops
    /// an empty component).
    pub fn to_hash(&self) -> Option<Value> {
        if self.is_bare() {
            return None;
        }
        let mut object = Map::new();
        if !self.number.is_empty() {
            object.insert("number".to_string(), Value::String(self.number.clone()));
        }
        if !self.year.is_empty() {
            object.insert("year".to_string(), Value::String(self.year.clone()));
        }
        if !self.month.is_empty() {
            object.insert("month".to_string(), Value::String(self.month.clone()));
        }
        if !self.month_end.is_empty() {
            object.insert(
                "month_end".to_string(),
                Value::String(self.month_end.clone()),
            );
        }
        if !self.year_end.is_empty() {
            object.insert("year_end".to_string(), Value::String(self.year_end.clone()));
        }
        if self.has_revision {
            object.insert("has_revision".to_string(), Value::Bool(true));
        }
        if !self.suffix.is_empty() {
            object.insert("suffix".to_string(), Value::String(self.suffix.clone()));
        }
        Some(Value::Object(object))
    }

    /// Read a wire `supplement` hash.
    pub fn from_hash(hash: &Value) -> Option<Self> {
        let object = hash.as_object()?;
        let field = |name: &str| {
            object
                .get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Some(NistSupplement {
            number: field("number"),
            year: field("year"),
            month: field("month"),
            month_end: field("month_end"),
            year_end: field("year_end"),
            has_revision: object
                .get("has_revision")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            suffix: field("suffix"),
        })
    }
}

/// Split a fused `Jun1925` into its month and year.
fn split_month_year(value: &str) -> Option<(String, String)> {
    let digits = value.len() - value.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits != 4 {
        return None;
    }
    let split = value.len() - digits;
    let month = &value[..split];
    if !(3..=9).contains(&month.len()) || !month.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((month.to_string(), value[split..].to_string()))
}

/// The stage component (`Components::Stage`): `ipd`, `fpd`, `2pd`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NistStage {
    /// The stage id (`i`, `f`, `1`-`9`).
    pub id: String,
    /// The stage type (`pd`, `wd`, `prd`).
    pub kind: String,
}

impl NistStage {
    /// `Stage#to_s`: the id and the type glued.
    pub fn render(&self) -> String {
        if self.id.is_empty() || self.kind.is_empty() {
            return String::new();
        }
        format!("{}{}", self.id, self.kind)
    }

    /// The wire shape.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("id".to_string(), Value::String(self.id.clone()));
        object.insert("type".to_string(), Value::String(self.kind.clone()));
        Value::Object(object)
    }

    /// Read a wire `stage` hash.
    pub fn from_hash(hash: &Value) -> Option<Self> {
        let object = hash.as_object()?;
        Some(NistStage {
            id: object
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            kind: object
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        })
    }
}

// ---------------------------------------------------------------------------
// The class family
// ---------------------------------------------------------------------------

/// What concrete NIST class an identifier belongs to (`Pubid::Nist::
/// Identifiers::*` in the reference).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NistKind {
    /// A Special Publication (`NIST SP 800-53`).
    SpecialPublication,
    /// A Federal Information Processing Standard (`FIPS PUB 197`).
    Fips,
    /// An Interagency Report (`NIST IR 8115`).
    InteragencyReport,
    /// A Handbook (`NIST HB 130`).
    Handbook,
    /// A Technical Note (`NIST TN 1297`).
    TechnicalNote,
    /// An NBS Circular (`NBS CIRC 13`).
    Circular,
    /// An NBS Circular supplement wrapper (the V1-compat update forms).
    CircularSupplement,
    /// An NBS CRPL report (`NBS CRPL 4-M-5`).
    CrplReport,
    /// An NBS Report (`NBS RPT 8079`).
    Report,
    /// An NBS Monograph (`NBS MONO 158`).
    Monograph,
    /// An NBS Miscellaneous Publication (`NBS MP 39`).
    MiscellaneousPublication,
    /// A Grant/Contractor Report (`NIST GCR 17-917-45`).
    GrantContractorReport,
    /// An NCSTAR report (`NIST NCSTAR 1-1Cv1`).
    Ncstar,
    /// An OWMWP proceedings (`NIST OWMWP 06-13e2018`).
    Owmwp,
    /// An NSRDS volume (`NBS NSRDS 35v1`).
    Nsrds,
    /// An NBS Letter Circular (`NBS LC 378`).
    LetterCircular,
    /// An NBS Commercial Standard (`NBS CS 102`).
    CommercialStandard,
    /// The emergency Commercial Standard (`NBS CS-E 104e1943`).
    CommercialStandardEmergency,
    /// The Commercial Standards Monthly (`NBS CSM v6n1`).
    CommercialStandardsMonthly,
    /// The date-style document (`NIST 2022-04-15 001`).
    DatedDocument,
    /// The untyped base class (every other series: `AMS`, `BH`, `CSWP`, …).
    Base,
}

use NistKind::*;

impl NistKind {
    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            SpecialPublication => "pubid:nist:special-publication",
            Fips => "pubid:nist:federal-information-processing-standards",
            InteragencyReport => "pubid:nist:interagency-report",
            Handbook => "pubid:nist:handbook",
            TechnicalNote => "pubid:nist:technical-note",
            Circular => "pubid:nist:circular",
            CircularSupplement => "pubid:nist:circular-supplement",
            CrplReport => "pubid:nist:crpl-report",
            Report => "pubid:nist:report",
            Monograph => "pubid:nist:monograph",
            MiscellaneousPublication => "pubid:nist:miscellaneous-publication",
            GrantContractorReport => "pubid:nist:grant-contractor-report",
            Ncstar => "pubid:nist:ncstar",
            Owmwp => "pubid:nist:owmwp",
            Nsrds => "pubid:nist:nsrds",
            LetterCircular => "pubid:nist:letter-circular",
            CommercialStandard => "pubid:nist:commercial-standard",
            CommercialStandardEmergency => "pubid:nist:commercial-standard-emergency",
            CommercialStandardsMonthly => "pubid:nist:commercial-standards-monthly",
            DatedDocument => "pubid:nist:dated-document",
            Base => "pubid:nist:identifier",
        }
    }

    /// The tag → kind dispatch (`from_hash`).
    pub fn from_type_tag(tag: &str) -> Option<Self> {
        [
            SpecialPublication,
            Fips,
            InteragencyReport,
            Handbook,
            TechnicalNote,
            Circular,
            CircularSupplement,
            CrplReport,
            Report,
            Monograph,
            MiscellaneousPublication,
            GrantContractorReport,
            Ncstar,
            Owmwp,
            Nsrds,
            LetterCircular,
            CommercialStandard,
            CommercialStandardEmergency,
            CommercialStandardsMonthly,
            DatedDocument,
            Base,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// `self.series_code`: the normalized series the renders print.
    pub fn series_code(self) -> &'static str {
        match self {
            SpecialPublication => "SP",
            Fips => "FIPS",
            InteragencyReport => "IR",
            Handbook => "HB",
            TechnicalNote => "TN",
            Circular | CircularSupplement => "CIRC",
            CrplReport => "CRPL",
            Report => "RPT",
            Monograph => "MONO",
            MiscellaneousPublication => "MP",
            GrantContractorReport => "GCR",
            Ncstar => "NCSTAR",
            Owmwp => "OWMWP",
            Nsrds => "NSRDS",
            LetterCircular => "LC",
            CommercialStandard => "CS",
            CommercialStandardEmergency => "CS-E",
            CommercialStandardsMonthly => "CSM",
            DatedDocument | Base => "",
        }
    }

    /// `self.default_publisher`: the publisher the class assumes. The empty
    /// string means "none" (FIPS prints no default prefix).
    pub fn default_publisher(self) -> &'static str {
        match self {
            Circular
            | CircularSupplement
            | CrplReport
            | Report
            | MiscellaneousPublication
            | Nsrds
            | LetterCircular
            | CommercialStandard => "NBS",
            Fips => "",
            CommercialStandardsMonthly => "NBS",
            other => {
                let _ = other;
                "NIST"
            }
        }
    }

    /// `self.series_default_publisher`: the publisher a series implies when
    /// the input spells none (the gem's #704 rule).
    pub fn series_default_publisher(self) -> Option<&'static str> {
        match self {
            Fips | SpecialPublication => Some("NIST"),
            _ => None,
        }
    }

    /// `self.default_series`: the series an input implies when it spells
    /// none (the gem's default-series plain-number branch, pubid#711).
    pub fn default_series(self) -> Option<&'static str> {
        match self {
            SpecialPublication => Some("SP"),
            _ => None,
        }
    }

    /// Whether `to_s` defaults to the short style even for an MR-parsed
    /// input (the reference's `InteragencyReport`, `Report`,
    /// `MiscellaneousPublication` and `Monograph` overrides).
    pub fn forces_short(self) -> bool {
        matches!(
            self,
            InteragencyReport | Report | MiscellaneousPublication | Monograph
        )
    }
}

// ---------------------------------------------------------------------------
// The identifier
// ---------------------------------------------------------------------------

/// The NIST identifier.
#[derive(Debug, Clone, PartialEq)]
pub struct NistIdentifier {
    /// The concrete class.
    pub kind: NistKind,
    /// The publisher (`NIST` / `NBS`).
    pub publisher: Option<String>,
    /// The series code as parsed (`SP`, `LCIRC`, `NWIRP GCR`).
    pub series: Option<NistCode>,
    /// The SP subseries (`800` of `800-53`).
    pub subseries: Option<NistCode>,
    /// The document number (a bare string: NIST never populated the Code).
    pub number: Option<String>,
    /// The edition / revision carrier.
    pub edition: Option<NistEdition>,
    /// The volume.
    pub volume: Option<String>,
    /// The part / issue / letter suffix.
    pub part: Option<NistPart>,
    /// The draft stage.
    pub stage: Option<NistStage>,
    /// The dotted version component (`ver1.0.2`).
    pub version_component: Option<String>,
    /// The update component.
    pub update_component: Option<NistUpdate>,
    /// The legacy update attribute (always the same value as the component).
    pub update: Option<NistUpdate>,
    /// The translation component (a 3-letter code).
    pub translation_component: Option<String>,
    /// The legacy translation attribute (the parenthesised face).
    pub translation: Option<String>,
    /// The standalone issue number.
    pub issue_number: Option<String>,
    /// The format the input spelled (`mr`; absent means short).
    pub parsed_format: Option<String>,
    /// Whether the input spelled a publisher.
    pub publisher_was_parsed: bool,
    /// The supplement. `Some(bare)` is the `sup` marker; `None` is no
    /// supplement at all.
    pub supplement: Option<NistSupplement>,
    /// The errata marker.
    pub errata: Option<String>,
    /// The index marker.
    pub index: Option<String>,
    /// The insert marker.
    pub insert: Option<String>,
    /// The section number.
    pub section: Option<String>,
    /// The appendix marker.
    pub appendix: Option<String>,
    /// The addendum marker (`true` when the input spelled no number).
    pub addendum: Option<String>,
    /// The addendum number.
    pub addendum_number: Option<String>,
    /// The legacy edition year (the TN "date IS edition" branch).
    pub edition_year: Option<String>,
    /// The wrapped base document (the supplement wrapper).
    pub base: Option<Box<NistIdentifier>>,
    /// A range supplement's start (`Jun1925`).
    pub supplement_date_range_start: Option<String>,
    /// A range supplement's end.
    pub supplement_date_range_end: Option<String>,
    /// The wrapper's implicit-supplement flag (`145r11/1925`).
    pub implicit_supplement: bool,
    /// The CRPL underscore range (`1-2_3-1`).
    pub range_notation: Option<String>,
    /// The CRPL letter prefix (`c4-4`, `m-5`).
    pub prefix: Option<String>,
    /// The dated document's year.
    pub date_year: Option<String>,
    /// The dated document's month.
    pub date_month: Option<String>,
    /// The dated document's day.
    pub date_day: Option<String>,
    /// The dated document's sequence number.
    pub dated_seq: Option<String>,
    /// The bare parenthesised year (`NIST Research Library (2022)`).
    pub year: Option<String>,
    /// The legacy dotted version string.
    pub version: Option<String>,
    /// The legacy draft attribute.
    pub draft: Option<String>,
    /// The `-draft N` ordinal.
    pub draft_number: Option<String>,
    /// The `Npd` public draft ordinal.
    pub public_draft: Option<String>,
    /// The CIRC revised date (`revJune1908`).
    pub revised_date: Option<String>,
    /// The transient revision year (folded into an update at the end of the
    /// construction).
    pub revision_year: Option<String>,
    /// The transient revision month.
    pub revision_month: Option<String>,
    /// The dashed part suffixes.
    pub parts: Vec<String>,
}

impl NistIdentifier {
    /// An identifier of `kind` with every attribute unset.
    pub fn new(kind: NistKind) -> Self {
        NistIdentifier {
            kind,
            publisher: None,
            series: None,
            subseries: None,
            number: None,
            edition: None,
            volume: None,
            part: None,
            stage: None,
            version_component: None,
            update_component: None,
            update: None,
            translation_component: None,
            translation: None,
            issue_number: None,
            parsed_format: None,
            publisher_was_parsed: true,
            supplement: None,
            errata: None,
            index: None,
            insert: None,
            section: None,
            appendix: None,
            addendum: None,
            addendum_number: None,
            edition_year: None,
            base: None,
            supplement_date_range_start: None,
            supplement_date_range_end: None,
            implicit_supplement: false,
            range_notation: None,
            prefix: None,
            date_year: None,
            date_month: None,
            date_day: None,
            dated_seq: None,
            year: None,
            version: None,
            draft: None,
            draft_number: None,
            public_draft: None,
            revised_date: None,
            revision_year: None,
            revision_month: None,
            parts: Vec::new(),
        }
    }

    /// `#series_code` — the class's normalized series.
    pub fn series_code(&self) -> &'static str {
        self.kind.series_code()
    }

    /// The series the renders print: the class's `series_code` when it has
    /// one, else the parsed series.
    fn effective_series(&self) -> Option<String> {
        if !self.kind.series_code().is_empty() {
            return Some(self.kind.series_code().to_string());
        }
        self.series.as_ref().map(|code| code.value.clone())
    }

    /// The publisher the short and MR faces print: only one the input
    /// spelled (the gem's `printed_publisher` / the `publisher_was_parsed`
    /// view).
    fn printed_publisher(&self) -> Option<&str> {
        if self.publisher_was_parsed {
            self.publisher.as_deref()
        } else {
            None
        }
    }

    /// `#supplement_short`: the short-form supplement fragment.
    fn supplement_short(&self) -> String {
        let Some(supplement) = &self.supplement else {
            return String::new();
        };
        let prefix = if supplement.is_range() && self.number.is_none() {
            " "
        } else {
            ""
        };
        let rendered = supplement.render();
        format!(
            "{prefix}{}",
            if rendered.is_empty() {
                "sup"
            } else {
                &rendered
            }
        )
    }

    /// `#append_short_components`: the optional component tail of the short
    /// (human) face.
    fn append_short_components(&self, skip_part: bool) -> String {
        let mut result = String::new();
        let effective_part = if skip_part { None } else { self.part.as_ref() };

        // Volume and part (`v6n1`, `pt1`), then a standalone volume, then a
        // standalone issue number.
        if let (Some(volume), Some(part)) = (self.volume.as_deref(), effective_part) {
            result.push_str(&format!(" v{volume}{}", part.render()));
        } else if let Some(part) = effective_part {
            result.push_str(&part.render());
        } else if let (Some(volume), true) = (self.volume.as_deref(), self.issue_number.is_none()) {
            result.push_str(&format!("v{volume}"));
        } else if let (Some(volume), Some(issue)) =
            (self.volume.as_deref(), self.issue_number.as_deref())
        {
            result.push_str(&format!("v{volume}n{issue}"));
        } else if let Some(issue) = self.issue_number.as_deref() {
            result.push_str(&format!("n{issue}"));
        }

        if let Some(edition) = &self.edition {
            if !self.deferred_dash_edition() {
                if !edition.original_prefix.is_empty() || self.number.is_some() {
                    result.push_str(&edition.render());
                } else {
                    result.push_str(&format!(" {}", edition.render()));
                }
            }
        }

        if let Some(version) = &self.version_component {
            result.push_str(&format!("ver{version}"));
        } else if let Some(version) = &self.version {
            result.push_str(&format!("ver{version}"));
        }

        result.push_str(&self.supplement_short());

        if let Some(errata) = &self.errata {
            result.push_str(errata);
        }
        if self.insert.is_some() {
            result.push_str("insert");
        }
        if let Some(section) = &self.section {
            result.push_str(&format!("sec{section}"));
        }
        if self.index.is_some() {
            result.push_str("indx");
        }
        if self.appendix.is_some() {
            result.push_str("app");
        }
        if self.addendum.is_some() || self.addendum_number.is_some() {
            result.push_str(" Add.");
        }

        if let Some(update) = &self.update_component {
            result.push_str(&update.render(false));
        } else if let Some(update) = &self.update {
            result.push_str(&format!("-upd{}", update.number));
        }

        // A historical dash edition ("-N") deferred from the edition slot:
        // the grammar reads the "-N" after the update, not after the
        // number, so it re-parses to the same edition (pubid#954).
        if self.deferred_dash_edition() {
            if let Some(edition) = &self.edition {
                result.push_str(&edition.render());
            }
        }

        if let Some(draft_number) = &self.draft_number {
            result.push_str(&format!(" {draft_number}pd"));
        } else if let Some(draft) = &self.draft {
            if draft.contains("draft") && !draft.contains("Draft)") {
                result.push_str("-draft");
            }
        }

        if let Some(stage) = &self.stage {
            let rendered = stage.render();
            if !rendered.is_empty() {
                result.push_str(&format!(" {rendered}"));
            }
        }

        if let Some(translation) = &self.translation_component {
            result.push_str(&format!("({translation})"));
        } else if let Some(translation) = &self.translation {
            result.push_str(&format!(" {translation}"));
        }

        result
    }

    /// A historical dash edition ("-1") glued to the number reads back as
    /// part of the report number ("NBS TN 7C-1" -> number "7C-1"), not as
    /// an edition — so with an update also present the render/parse
    /// closure breaks. The grammar reads the "-N" after the update
    /// ("NBS TN 7C/Upd89-1"), so render it there instead (pubid#954).
    fn deferred_dash_edition(&self) -> bool {
        self.edition.as_ref().is_some_and(|edition| {
            edition.kind == "-"
                && edition.additional_text.is_empty()
                && (self.update_component.is_some() || self.update.is_some())
        })
    }

    /// `#append_mr_components`: the optional component tail of the MR face.
    fn append_mr_components(&self, skip_part: bool) -> String {
        let mut result = String::new();
        let effective_part = if skip_part { None } else { self.part.as_ref() };

        if let (Some(volume), Some(part)) = (self.volume.as_deref(), effective_part) {
            result.push_str(&format!("v{volume}{}", part.render()));
        } else if let Some(part) = effective_part {
            result.push_str(&part.render());
        } else if let (Some(volume), true) = (self.volume.as_deref(), self.issue_number.is_none()) {
            result.push_str(&format!("v{volume}"));
        } else if let (Some(volume), Some(issue)) =
            (self.volume.as_deref(), self.issue_number.as_deref())
        {
            result.push_str(&format!("v{volume}n{issue}"));
        } else if let Some(issue) = self.issue_number.as_deref() {
            result.push_str(&format!("n{issue}"));
        }

        // With a number the edition glues per the NIST spec (`800-53r5`);
        // a series-only edition takes the dot (`NBS.CIRC.e2`).
        if let Some(edition) = &self.edition {
            if self.number.is_some() {
                result.push_str(&edition.render());
            } else {
                result.push_str(&format!(".{}", edition.render()));
            }
        }

        if let Some(version) = &self.version_component {
            result.push_str(&format!("ver{version}"));
        }

        if self.supplement.is_some() {
            let rendered = self.supplement_short();
            if self.number.is_some() {
                result.push_str(&rendered);
            } else {
                result.push_str(&format!(".{rendered}"));
            }
        }

        if let Some(update) = &self.update_component {
            result.push_str(&update.render(true));
        }

        if let Some(stage) = &self.stage {
            result.push_str(&format!(".{}", stage.render()));
        }

        if self.addendum.is_some() || self.addendum_number.is_some() {
            result.push_str(".Add.");
        }

        if let Some(section) = &self.section {
            result.push_str(&format!(".sec{section}"));
        }
        if self.index.is_some() {
            result.push_str(".indx");
        }

        if let Some(translation) = &self.translation_component {
            result.push_str(&format!(".{translation}"));
        }

        result
    }

    /// `#to_short_style`.
    fn to_short_style(&self) -> String {
        match self.kind {
            CommercialStandardEmergency => return self.emergency_short_style(),
            MiscellaneousPublication | Report => return self.publisher_series_short_style(),
            _ => {}
        }

        let mut result = String::new();
        let effective_publisher =
            if self.publisher_was_parsed && self.kind != CommercialStandardsMonthly {
                self.publisher.clone()
            } else if self.kind == CommercialStandardsMonthly {
                Some("NBS".to_string())
            } else {
                None
            };
        let effective_series = self.effective_series();

        if let Some(series) = effective_series.as_deref() {
            if series.starts_with("NBS ") {
                result.push_str(series);
            } else if let Some(publisher) = effective_publisher.as_deref() {
                result.push_str(&format!("{publisher} {series}"));
            } else if self.publisher_was_parsed {
                result.push_str(&format!("NIST {series}"));
            } else {
                result.push_str(series);
            }
        }

        if let Some(number) = &self.number {
            result.push_str(&format!(" {number}"));
        }
        for part in &self.parts {
            result.push_str(&format!("-{part}"));
        }

        if let (Some(year), true) = (self.year.as_deref(), self.number.is_none()) {
            result.push_str(&format!(" ({year})"));
        }

        result.push_str(&self.append_short_components(false));
        result
    }

    /// `CommercialStandardEmergency#to_short_style`.
    fn emergency_short_style(&self) -> String {
        let publisher = self.publisher.clone().unwrap_or_else(|| "NBS".to_string());
        let mut result = format!("{publisher} CS-E");
        if let Some(number) = &self.number {
            result.push_str(&format!(" {number}"));
        }
        result.push_str(&self.append_short_components(false));
        result
    }

    /// The `Report` / `MiscellaneousPublication` short styles: the class's
    /// own default publisher and series code, never the parsed ones.
    fn publisher_series_short_style(&self) -> String {
        let mut result = format!("{} {}", self.kind.default_publisher(), self.series_code());
        if let Some(number) = &self.number {
            result.push_str(&format!(" {number}"));
        }
        result.push_str(&self.append_short_components(false));
        result
    }

    /// The `Report` / `MiscellaneousPublication` MR styles.
    fn publisher_series_mr_style(&self) -> String {
        let mut result = format!("{}.{}", self.kind.default_publisher(), self.series_code());
        if let Some(number) = &self.number {
            result.push_str(&format!(".{number}"));
        }
        result.push_str(&self.append_mr_components(false));
        result
    }

    /// `#to_mr_style`.
    fn to_mr_style(&self) -> String {
        match self.kind {
            Fips => return self.fips_mr_style(),
            Monograph => return self.monograph_mr_style(),
            MiscellaneousPublication | Report => return self.publisher_series_mr_style(),
            DatedDocument => {
                return format!(
                    "{}.{}-{}.{}",
                    self.publisher.clone().unwrap_or_else(|| "NIST".to_string()),
                    self.date_year.clone().unwrap_or_default(),
                    self.date_month.clone().unwrap_or_default(),
                    self.dated_seq.clone().unwrap_or_default()
                )
            }
            _ => {}
        }

        let mut result = self.publisher.clone().unwrap_or_else(|| "NIST".to_string());
        if let Some(series) = self.effective_series() {
            result.push_str(&format!(".{}", mr_series_face(&series)));
        }
        if let Some(number) = &self.number {
            result.push_str(&format!(".{number}"));
        }
        for part in &self.parts {
            result.push_str(&format!("-{part}"));
        }
        result.push_str(&self.append_mr_components(false));
        result
    }

    /// `FederalInformationProcessingStandards#to_mr_style`: the printed
    /// publisher only, and the part in its dash notation.
    fn fips_mr_style(&self) -> String {
        let mut result = match self.printed_publisher() {
            Some(publisher) => format!("{publisher}.{}", self.series_code()),
            None => self.series_code().to_string(),
        };
        if let Some(number) = &self.number {
            result.push_str(&format!(".{number}"));
        }
        if let Some(part) = &self.part {
            result.push_str(&format!("-{}", part.value));
        }
        for part in &self.parts {
            result.push_str(&format!("-{part}"));
        }
        result.push_str(&self.append_mr_components(true));
        result
    }

    /// `Monograph#to_mr_style`: the MR series face is `MN`, never `MONO`.
    fn monograph_mr_style(&self) -> String {
        let publisher = self
            .publisher
            .clone()
            .unwrap_or_else(|| self.kind.default_publisher().to_string());
        let mut result = format!("{publisher}.MN");
        if let Some(number) = &self.number {
            result.push_str(&format!(".{number}"));
        }
        result.push_str(&self.append_mr_components(false));
        result
    }

    /// `FederalInformationProcessingStandards#to_short_style`.
    fn fips_short_style(&self) -> String {
        let mut result = match self.printed_publisher() {
            Some("NIST") => "FIPS PUB".to_string(),
            Some(publisher) => format!("{publisher} {}", self.series_code()),
            None => self.series_code().to_string(),
        };

        if let Some(number) = &self.number {
            // A number-year pattern converts to the edition face
            // (`14-1971` → `14e1971`); a part keeps its dash (`140-3`).
            let year_form = re(r"^(\d{1,3})-(\d{4})$");
            match year_form.captures(number) {
                Some(captures) => result.push_str(&format!(" {}e{}", &captures[1], &captures[2])),
                None => result.push_str(&format!(" {number}")),
            }
        }

        if let Some(part) = &self.part {
            result.push_str(&format!("-{}", part.value));
        }
        result.push_str(&self.append_short_components(true));
        result
    }

    /// `CommercialStandardsMonthly#to_s`: the publisher, the `CSM` series
    /// and the volume/issue pair.
    fn csm_render(&self) -> String {
        let mut result = format!("{} {}", "NBS", "CSM");
        if let (Some(volume), Some(part)) = (self.volume.as_deref(), self.part.as_ref()) {
            result.push_str(&format!(" v{volume}{}", part.render_n()));
        } else if let Some(number) = &self.number {
            result.push_str(&format!(" {number}"));
        } else if let (Some(volume), Some(issue)) =
            (self.volume.as_deref(), self.issue_number.as_deref())
        {
            result.push_str(&format!(" v{volume}n{issue}"));
        }
        result
    }

    /// `CrplReport#to_s`: the publisher, the band series, the normalized
    /// number and the shared tail, then the range notation.
    fn crpl_render(&self) -> String {
        let series_to_render = match self.series.as_ref() {
            Some(series) if series.value.contains("CRPL-F-") => series.value.replace("NBS ", ""),
            _ => self.series_code().to_string(),
        };
        let mut result = format!("{} {}", self.kind.default_publisher(), series_to_render);
        if let Some(number) = &self.number {
            let num_value = crpl_normalized_number(number);
            if let Some(prefix) = &self.prefix {
                result.push_str(&format!(" {prefix}"));
            }
            result.push_str(&format!(" {num_value}"));
        }
        result.push_str(&self.append_short_components(false));
        if let Some(range) = &self.range_notation {
            result.push_str(range);
        }
        result
    }

    /// `DatedDocument#to_short_style`.
    fn dated_short_style(&self) -> String {
        format!(
            "{} {}-{}-{} {}",
            self.publisher.clone().unwrap_or_else(|| "NIST".to_string()),
            self.date_year.clone().unwrap_or_default(),
            self.date_month.clone().unwrap_or_default(),
            self.date_day.clone().unwrap_or_default(),
            self.dated_seq.clone().unwrap_or_default()
        )
    }

    /// `TechnicalNote#to_short_style`: the base style, then a year-only
    /// edition tail spelled with `e` instead of the dash.
    fn technical_note_short_style(&self) -> String {
        let mut result = self.to_short_style();
        if self.edition.is_none() && self.edition_year.is_some() {
            let year_form = re(r"-(\d{4})$");
            let month_year_form = re(r"-([A-Za-z]{3,9})(\d{4})$");
            result = year_form.replace_all(&result, "e$1").to_string();
            result = month_year_form.replace_all(&result, "e$1$2").to_string();
        }
        result
    }

    /// `Identifier#to_s`: the class's own render dispatch.
    pub fn to_human(&self) -> String {
        // The supplement wrapper composes over its base.
        if self.kind == CircularSupplement {
            return self.supplement_wrapper_render();
        }

        let mut result = match self.kind {
            CommercialStandardsMonthly => self.csm_render(),
            CrplReport => self.crpl_render(),
            DatedDocument => self.dated_short_style(),
            Fips => {
                if self.parsed_format.as_deref() == Some("mr") {
                    self.fips_mr_style()
                } else {
                    self.fips_short_style()
                }
            }
            TechnicalNote => {
                if self.parsed_format.as_deref() == Some("mr") {
                    self.to_mr_style()
                } else {
                    self.technical_note_short_style()
                }
            }
            _ => {
                if self.parsed_format.as_deref() == Some("mr") && !self.kind.forces_short() {
                    self.to_mr_style()
                } else {
                    self.to_short_style()
                }
            }
        };

        // CIRC rewrites a trailing `e<year>` into `<number>e<id>.<year>`.
        if self.kind == Circular {
            if let Some(edition) = &self.edition {
                if edition.kind == "e" && is_four_digits(&edition.additional_text) {
                    let tail = re(r"e(\d{4})$");
                    result = tail
                        .replace_all(
                            &result,
                            format!("e{}.{}", edition.id, edition.additional_text),
                        )
                        .to_string();
                }
            }
        }

        // HB rewrites `e2.1955` into `e2-1955`.
        if self.kind == Handbook {
            if let Some(edition) = &self.edition {
                if !edition.additional_text.is_empty() {
                    let from =
                        format!("{}{}.{}", edition.kind, edition.id, edition.additional_text);
                    let to = format!("{}{}-{}", edition.kind, edition.id, edition.additional_text);
                    result = result.replace(&from, &to);
                }
            }
        }

        result
    }

    /// `SupplementIdentifier#render_plain` + `CircularSupplement#to_s`.
    fn supplement_wrapper_render(&self) -> String {
        if let (Some(start), Some(end)) = (
            self.supplement_date_range_start.as_deref(),
            self.supplement_date_range_end.as_deref(),
        ) {
            return format!("NBS CIRC sup{start}-{end}");
        }
        let Some(base) = &self.base else {
            // A base-less wrapper renders as its own class would.
            let mut bare = self.clone();
            bare.kind = Circular;
            return bare.to_human();
        };
        let mut result = base.to_human();
        if let Some(update) = &self.update {
            if !self.implicit_supplement {
                result.push_str("sup");
            }
            result.push_str(&update.render(false));
            return result;
        }
        result.push_str("sup");
        if let Some(edition) = &self.edition {
            if !edition.id.is_empty() {
                if edition.id.starts_with(|c: char| c.is_ascii_uppercase()) {
                    result.push_str(&edition.id);
                } else {
                    result.push_str(&format!("-{}", edition.id));
                }
            }
        }
        result
    }

    /// `UrnGenerator#generate`.
    pub fn to_urn(&self) -> String {
        let mut parts: Vec<String> = vec!["urn".to_string(), "nist".to_string()];

        // A supplement wrapper delegates `series` to its base.
        let urn_series = if self.kind == CircularSupplement {
            self.base
                .as_ref()
                .and_then(|base| base.series.as_ref())
                .map(|series| series.value.clone())
                .unwrap_or_default()
        } else {
            self.series
                .as_ref()
                .map(|series| series.value.clone())
                .unwrap_or_default()
        };
        let series_segment = if !urn_series.is_empty() {
            urn_series
        } else if !self.series_code().is_empty() {
            self.series_code().to_string()
        } else {
            "sp".to_string()
        };
        parts.push(series_segment.to_lowercase());

        let mut identifier_parts: Vec<String> = Vec::new();
        if let Some(number) = &self.number {
            identifier_parts.push(number.clone());
        }
        for part in &self.parts {
            identifier_parts.push(format!("-{part}"));
        }
        if let Some(edition) = &self.edition {
            identifier_parts.push(edition.render());
        }
        if let Some(volume) = &self.volume {
            identifier_parts.push(format!("v{volume}"));
        }
        if let Some(part) = &self.part {
            identifier_parts.push(part.render());
        }
        if let (Some(volume), Some(issue)) = (self.volume.as_deref(), self.issue_number.as_deref())
        {
            identifier_parts.push(format!("v{volume}n{issue}"));
        }
        if let Some(version) = &self.version_component {
            identifier_parts.push(format!("ver{version}"));
        } else if let Some(version) = &self.version {
            identifier_parts.push(format!("ver.{version}"));
        }
        if let Some(update) = &self.update_component {
            identifier_parts.push(update.render(false));
        } else if let Some(update) = &self.update {
            identifier_parts.push(format!("-upd{}", update.number));
        }
        if let Some(stage) = &self.stage {
            let rendered = stage.render();
            if !rendered.is_empty() {
                identifier_parts.push(rendered);
            }
        }

        // The supplement: a range, a revision, a valued form, or — the
        // retained quirk — an ABSENT supplement still emits `supp`, while a
        // present-but-empty one emits nothing.
        match &self.supplement {
            Some(supplement) if supplement.is_range() => identifier_parts.push(format!(
                "supp{}{}-{}{}",
                supplement.month, supplement.year, supplement.month_end, supplement.year_end
            )),
            Some(supplement) if supplement.has_revision => {
                identifier_parts.push("supprev".to_string())
            }
            Some(supplement) if !supplement.value_string().is_empty() => {
                let value = supplement.value_string();
                if value.starts_with(|c: char| c.is_ascii_uppercase()) {
                    identifier_parts.push(format!("supp{value}"));
                } else {
                    identifier_parts.push(format!("supp-{value}"));
                }
            }
            Some(_) => {}
            None => identifier_parts.push("supp".to_string()),
        }

        if let Some(errata) = &self.errata {
            identifier_parts.push(errata.clone());
        }
        if self.addendum.is_some() || self.addendum_number.is_some() {
            identifier_parts.push("add.".to_string());
        }
        if let Some(draft_number) = &self.draft_number {
            identifier_parts.push(format!("{draft_number}pd"));
        } else if let Some(draft) = &self.draft {
            if draft.contains("draft") {
                identifier_parts.push("-draft".to_string());
            }
        }
        if self.index.is_some() {
            identifier_parts.push("index".to_string());
        }
        if self.insert.is_some() {
            identifier_parts.push("insert".to_string());
        }
        if let Some(section) = &self.section {
            identifier_parts.push(format!("sec{section}"));
        }
        if self.appendix.is_some() {
            identifier_parts.push("app".to_string());
        }

        if !identifier_parts.is_empty() {
            parts.push(identifier_parts.join("."));
        }

        if let Some(translation) = &self.translation_component {
            parts.push(translation.to_lowercase());
        } else if let Some(translation) = &self.translation {
            parts.push(translation.to_lowercase());
        }

        parts.join(":")
    }
}

/// The MR series faces whose value keeps a space but prints dotted (the
/// gem's `MR_SERIES_FACES`).
fn mr_series_face(series: &str) -> String {
    match series {
        "NWIRP GCR" => "NWIRP.GCR".to_string(),
        other => other.to_string(),
    }
}

/// `CrplReport#normalized_number`: `c4-4` → `4-4`, `4-m-5` → `4-M-5`.
fn crpl_normalized_number(number: &str) -> String {
    let mut value = number.to_string();
    if let Some(stripped) = value.strip_prefix('c') {
        if stripped.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return stripped.to_string();
        }
    }
    if value.contains("-m-") {
        value = value.replace("-m-", "-M-");
    } else if value.starts_with("m-") {
        value = format!("M-{}", &value[2..]);
    }
    value
}

// ---------------------------------------------------------------------------
// The canonical hash
// ---------------------------------------------------------------------------

impl NistIdentifier {
    /// The canonical hash (`Identifier#to_hash` + `compact_hash!`): every
    /// attribute whose value is set and differs from its default, with the
    /// single-value components flattened to bare scalars and the build
    /// artifacts (`first_number` / `second_number`) dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "_type".to_string(),
            Value::String(self.kind.type_tag().to_string()),
        );

        if let Some(number) = &self.number {
            object.insert("number".to_string(), Value::String(number.clone()));
        }
        if let Some(edition) = &self.edition {
            if !edition.is_empty() {
                object.insert("edition".to_string(), edition.to_hash());
            }
        }
        if let Some(publisher) = &self.publisher {
            object.insert("publisher".to_string(), Value::String(publisher.clone()));
        }
        if let Some(series) = &self.series {
            object.insert("series".to_string(), Value::String(series.value.clone()));
        }
        if let Some(subseries) = &self.subseries {
            object.insert(
                "subseries".to_string(),
                Value::String(subseries.value.clone()),
            );
        }
        if let Some(part) = &self.part {
            if !part.value.is_empty() {
                object.insert("part".to_string(), part.to_hash());
            }
        }
        if let Some(supplement) = &self.supplement {
            if let Some(hash) = supplement.to_hash() {
                object.insert("supplement".to_string(), hash);
            }
        }
        if let Some(update) = &self.update_component {
            if !update.is_empty() {
                object.insert("update_component".to_string(), update.to_hash());
            }
        }
        if let Some(update) = &self.update {
            if !update.is_empty() {
                object.insert("update".to_string(), update.to_hash());
            }
        }
        if let Some(format) = &self.parsed_format {
            object.insert("parsed_format".to_string(), Value::String(format.clone()));
        }
        if !self.publisher_was_parsed {
            object.insert("publisher_was_parsed".to_string(), Value::Bool(false));
        }
        if let Some(translation) = &self.translation_component {
            let mut component = Map::new();
            component.insert("code".to_string(), Value::String(translation.clone()));
            object.insert(
                "translation_component".to_string(),
                Value::Object(component),
            );
        }
        if let Some(translation) = &self.translation {
            object.insert(
                "translation".to_string(),
                Value::String(translation.clone()),
            );
        }
        if let Some(stage) = &self.stage {
            object.insert("stage".to_string(), stage.to_hash());
        }
        if let Some(version) = &self.version_component {
            let mut component = Map::new();
            component.insert("value".to_string(), Value::String(version.clone()));
            object.insert("version_component".to_string(), Value::Object(component));
        }
        if let Some(volume) = &self.volume {
            object.insert("volume".to_string(), Value::String(volume.clone()));
        }
        if let Some(issue) = &self.issue_number {
            let mut component = Map::new();
            component.insert("number".to_string(), Value::String(issue.clone()));
            object.insert("issue_number".to_string(), Value::Object(component));
        }
        for (field, key) in [
            (&self.section, "section"),
            (&self.index, "index"),
            (&self.insert, "insert"),
            (&self.appendix, "appendix"),
            (&self.errata, "errata"),
            (&self.addendum, "addendum"),
            (&self.addendum_number, "addendum_number"),
            (&self.edition_year, "edition_year"),
            (&self.version, "version"),
            (&self.draft, "draft"),
            (&self.draft_number, "draft_number"),
            (&self.revised_date, "revised_date"),
            (&self.revision_year, "revision_year"),
            (&self.revision_month, "revision_month"),
            (&self.range_notation, "range_notation"),
            (&self.prefix, "prefix"),
            (
                &self.supplement_date_range_start,
                "supplement_date_range_start",
            ),
            (&self.supplement_date_range_end, "supplement_date_range_end"),
            (&self.date_year, "date_year"),
            (&self.date_month, "date_month"),
            (&self.date_day, "date_day"),
            (&self.dated_seq, "dated_seq"),
        ] {
            if let Some(value) = field {
                object.insert(key.to_string(), Value::String(value.clone()));
            }
        }
        if self.implicit_supplement {
            object.insert("implicit_supplement".to_string(), Value::Bool(true));
        }
        if let Some(base) = &self.base {
            object.insert("base".to_string(), base.to_hash());
        }
        Value::Object(object)
    }

    /// `Identifier.from_hash`: rebuild the identifier from a canonical hash.
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or(crate::error::Error::MissingAttribute { capture: "_type" })?;
        let kind =
            NistKind::from_type_tag(tag).ok_or_else(|| crate::error::Error::InvalidHash {
                detail: format!("unknown nist type tag {tag:?}"),
            })?;

        let mut identifier = NistIdentifier::new(kind);
        let text = |field: &str| -> Option<String> {
            hash.get(field)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };

        identifier.number = text("number");
        identifier.edition = hash.get("edition").and_then(NistEdition::from_hash);
        identifier.publisher = text("publisher");
        identifier.series = text("series").map(NistCode::new);
        identifier.subseries = text("subseries").map(NistCode::new);
        identifier.part = hash.get("part").and_then(NistPart::from_hash);
        identifier.supplement = hash.get("supplement").and_then(NistSupplement::from_hash);
        identifier.update_component = hash.get("update_component").and_then(NistUpdate::from_hash);
        identifier.update = hash.get("update").and_then(NistUpdate::from_hash);
        identifier.parsed_format = text("parsed_format");
        identifier.publisher_was_parsed = hash
            .get("publisher_was_parsed")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        identifier.translation_component = text("translation_component");
        if identifier.translation_component.is_none() {
            identifier.translation_component = hash
                .get("translation_component")
                .and_then(|component| component.get("code"))
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        identifier.translation = text("translation");
        identifier.stage = hash.get("stage").and_then(NistStage::from_hash);
        identifier.version_component = text("version_component");
        if identifier.version_component.is_none() {
            identifier.version_component = hash
                .get("version_component")
                .and_then(|component| component.get("value"))
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        identifier.volume = text("volume");
        identifier.issue_number = hash
            .get("issue_number")
            .and_then(|component| component.get("number"))
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.section = text("section");
        identifier.index = text("index");
        identifier.insert = text("insert");
        identifier.appendix = text("appendix");
        identifier.errata = text("errata");
        identifier.addendum = text("addendum");
        identifier.addendum_number = text("addendum_number");
        identifier.edition_year = text("edition_year");
        identifier.version = text("version");
        identifier.draft = text("draft");
        identifier.draft_number = text("draft_number");
        identifier.revised_date = text("revised_date");
        identifier.revision_year = text("revision_year");
        identifier.revision_month = text("revision_month");
        identifier.range_notation = text("range_notation");
        identifier.prefix = text("prefix");
        identifier.supplement_date_range_start = text("supplement_date_range_start");
        identifier.supplement_date_range_end = text("supplement_date_range_end");
        identifier.implicit_supplement = hash
            .get("implicit_supplement")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        identifier.date_year = text("date_year");
        identifier.date_month = text("date_month");
        identifier.date_day = text("date_day");
        identifier.dated_seq = text("dated_seq");
        identifier.year = hash
            .get("year")
            .and_then(Value::as_i64)
            .map(|year| year.to_string());
        identifier.base = match hash.get("base") {
            Some(base) if base.is_object() => Some(Box::new(NistIdentifier::from_hash(base)?)),
            _ => None,
        };

        // `derive_subseries`: an SP row's subseries is derived metadata the
        // parse always recomputes, so a row written before the derivation
        // existed still rebuilds the same value.
        if identifier.kind == SpecialPublication && identifier.subseries.is_none() {
            if let Some(code) = identifier.number.as_deref().and_then(derive_subseries_code) {
                identifier.subseries = Some(NistCode::new(code));
            }
        }

        // `apply_series_default_publisher`: a series that implies its
        // publisher fills it after the flag is read, so the bare face keeps
        // rendering bare.
        if identifier.publisher.is_none() && !identifier.publisher_was_parsed {
            identifier.publisher = identifier
                .kind
                .series_default_publisher()
                .map(str::to_string);
        }

        Ok(identifier)
    }
}

/// `Identifier.derive_subseries_code`: the SP subseries of a report-num-like
/// first number (`800-53` → `800`, `1190GB-12` → `1190GB`).
pub(super) fn derive_subseries_code(number: &str) -> Option<&str> {
    let first = number.split('-').next().unwrap_or(number);
    if SP_SUBSERIES.contains(&first) {
        return Some(first);
    }
    let digits = first.len() - first.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && first[digits..].starts_with("GB") {
        let code = &first[..digits + 2];
        if SP_SUBSERIES.contains(&code) {
            return Some(code);
        }
    }
    None
}

/// `Identifiers::SpecialPublication::SP_SUBSERIES`.
pub const SP_SUBSERIES: &[&str] = &[
    "250", "260", "300", "400", "480", "500", "700", "800", "823", "960", "1190GB", "1200", "1500",
    "1800", "1900", "2000", "2100",
];
