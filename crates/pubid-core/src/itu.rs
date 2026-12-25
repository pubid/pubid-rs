//! The `itu` flavor: the International Telecommunication Union
//! designations (`lib/pubid/itu/`) — the `ITU-T` / `ITU-R` / `ITU-D`
//! Recommendations with their series codes (`G.711`, `BT.2020-1`), the
//! Implementers' Guide codes (`G.Imp712`), the edition words and the
//! qualifier letters (`E.250 bis`, `D.200 R`, `D.502R`), the
//! `(V14)` revision marker, the `attachment` / series-group /
//! `Q.120-Q.139` range faces, the five supplement types
//! (`Suppl.` / `Amd.` / `Add.` / `Err.` / `Cor.`, plus ITU's own
//! `Technical Cor.`), the labelled `Annex` / `App.` wrappers over a
//! Recommendation, the label-less `Annex to ITU OB No. …`, the
//! N-way combined (`G.780/Y.1351/Z.1362`) and the common-text twin
//! (`| ISO/IEC …`), the study-group Questions (numeric
//! `ITU-R 234-1/7:` and letter-series `ITU-R S.[4/BL/2]:`), the
//! Handbooks (`ITU-R 23.HDB`), the Operational Bulletin (a sector-less
//! `ITU OB No. 1096`), the Reports and Resolutions (which number
//! independently of the Recommendations, so their leading word is part
//! of the identity), the Radio Regulations (`ITU-R RR`), and the
//! `SG17-C1000` contributions.
//!
//! The artifact binds the flat captures (`sector`, `series`, `number`,
//! `parts[].part`, the code-suffix faces, the date captures, the
//! supplement captures, …) plus three raw subtrees the builder walks
//! itself: `base` (the wrapped document of a supplement / annex /
//! appendix), `combined` (the joint designations) and `annex_to` (the
//! bulletin an `Annex to …` wraps). Because the bound map collects every
//! capture occurrence by name across the tree, a supplement whose base is
//! an annex hoists the nested `annex_number` to the top level — so the
//! builder dispatches the supplement branch **before** the annex/appendix
//! branches, exactly like the reference.
//!
//! The wire hash is FLAT (the reference's `StandardSerialization` /
//! `Supplement` `key_value` blocks): `sector`/`series`/`number`/`parts`/
//! … are bare top-level scalars read through the [`ItuCode`] component,
//! and the constant publisher (`ITU`) is never serialized.

use serde_json::{Map, Value};

use crate::artifact::itu_artifact;
use crate::bound::{capture_str, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// Parse an ITU identifier.
pub fn parse(input: &str) -> Result<ItuIdentifier> {
    ItuIdentifier::parse(input)
}

/// The ITU single-letter language codes (the only ones that render a
/// trailing `-X` suffix); the long forms API callers pass normalize to
/// these.
const LANGUAGE_LETTERS: [&str; 6] = ["E", "F", "A", "S", "C", "R"];

/// Long-form ↔ single-letter language map (`Identifiers::Base::LANGUAGES`).
fn normalize_language(raw: &str) -> String {
    match raw {
        "fr" => "F",
        "es" => "S",
        "ru" => "R",
        "ar" => "A",
        "zh" => "C",
        "en" => "E",
        other => other,
    }
    .to_string()
}

/// The Roman numerals of a printed bulletin date (`15.III.2016`).
const ROMAN_MONTHS: [&str; 12] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
];

/// `ITU-T D.271  (10/2016)` → `ITU-T D.271 (10/2016)`: whitespace is never
/// significant in an ITU identifier, so runs collapse to one space.
fn normalize_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Zero-pad a two-digit date field (`rjust(2, "0")`).
fn pad2(value: &str) -> String {
    if value.len() < 2 {
        format!("0{value}")
    } else {
        value.to_string()
    }
}

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

/// The ITU Code component (`Components::Code`):
/// `[Imp]NUMBER[suffix][.subseries][-parts][qualifier]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItuCode {
    /// The Implementers' Guide marker (`Imp` in `G.Imp712`).
    pub imp_marker: Option<String>,
    /// The document number (the leading zeros are the identity: `01`).
    pub number: String,
    /// The edition word (`bis` / `ter` / `quater` / `quarter`), stored
    /// without its space.
    pub series_suffix: Option<String>,
    /// The edition word was printed space-separated (`E.250 bis`).
    pub series_suffix_spaced: bool,
    /// The dot-separated subseries (`.2` of `G.722.2`).
    pub subseries: Option<String>,
    /// The dash-separated parts (`-1` of `BT.2020-1`).
    pub parts: Vec<String>,
    /// The trailing qualifier letter (`D.200 R`, the glued `D.502R`).
    pub qualifier: Option<String>,
    /// The qualifier letter was printed glued to the number.
    pub qualifier_glued: bool,
}

impl ItuCode {
    /// The print form. Segment order mirrors the grammar: a GLUED edition
    /// word is captured inside the code (before the subseries, the qualifier
    /// after the parts), a SPACED one afterwards — rendering the edition
    /// word unconditionally first would print `Q.11a bis` back as
    /// `Q.11 bisa`.
    pub fn render(&self) -> String {
        let mut result = format!(
            "{}{}",
            self.imp_marker.as_deref().unwrap_or(""),
            self.number
        );
        if let Some(suffix) = &self.series_suffix {
            if !self.series_suffix_spaced {
                result.push_str(suffix);
            }
        }
        if let Some(subseries) = &self.subseries {
            result.push('.');
            result.push_str(subseries);
        }
        for part in &self.parts {
            result.push('-');
            result.push_str(part);
        }
        if self.qualifier_glued {
            if let Some(qualifier) = &self.qualifier {
                result.push_str(qualifier);
            }
        }
        if self.series_suffix_spaced {
            if let Some(suffix) = &self.series_suffix {
                result.push(' ');
                result.push_str(suffix);
            }
        }
        if !self.qualifier_glued {
            if let Some(qualifier) = &self.qualifier {
                result.push(' ');
                result.push_str(qualifier);
            }
        }
        result
    }

    /// The space-free form the URN and the MR string interpolate — a space
    /// is not admissible inside a URN segment, and dropping the suffix
    /// instead would collapse `D.200` and `D.200 R` onto one URN.
    pub fn compact_s(&self) -> String {
        self.render().replace(' ', "")
    }

    /// The canonical hash columns (the flat `Code` fields of the standard
    /// serialization), appended to `object`.
    fn to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(imp_marker) = &self.imp_marker {
            object.insert("imp_marker".into(), imp_marker.clone().into());
        }
        object.insert("number".into(), self.number.clone().into());
        if let Some(series_suffix) = &self.series_suffix {
            object.insert("series_suffix".into(), series_suffix.clone().into());
        }
        if self.series_suffix_spaced {
            object.insert("series_suffix_spaced".into(), Value::Bool(true));
        }
        if let Some(subseries) = &self.subseries {
            object.insert("subseries".into(), subseries.clone().into());
        }
        if !self.parts.is_empty() {
            object.insert(
                "parts".into(),
                Value::Array(self.parts.iter().map(|part| part.clone().into()).collect()),
            );
        }
        if let Some(qualifier) = &self.qualifier {
            object.insert("qualifier".into(), qualifier.clone().into());
        }
        if self.qualifier_glued {
            object.insert("qualifier_glued".into(), Value::Bool(true));
        }
    }

    /// Rebuild the component from the flat columns; `None` when the row
    /// carries no `number` (the wrapper classes reach their number through
    /// `base` instead).
    fn from_hash(hash: &Value) -> Option<Self> {
        let number = hash.get("number")?;
        let number = match number {
            Value::String(text) => text.clone(),
            Value::Number(value) => value.to_string(),
            _ => return None,
        };
        Some(Self {
            imp_marker: optional_hash_str(hash, "imp_marker").map(str::to_string),
            number,
            series_suffix: optional_hash_str(hash, "series_suffix").map(str::to_string),
            series_suffix_spaced: hash.get("series_suffix_spaced") == Some(&Value::Bool(true)),
            subseries: optional_hash_str(hash, "subseries").map(str::to_string),
            parts: string_list(hash, "parts"),
            qualifier: optional_hash_str(hash, "qualifier").map(str::to_string),
            qualifier_glued: hash.get("qualifier_glued") == Some(&Value::Bool(true)),
        })
    }
}

/// One `/SERIES.CODE` joint designation (`Components::Designation`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItuDesignation {
    /// The designation's series letter(s) (`Y` of `/Y.1351`).
    pub series: Option<String>,
    /// The designation's code (`1351`, `-2`, the edition word, the
    /// qualifier letter).
    pub code: ItuCode,
}

impl ItuDesignation {
    /// The print form: `Y.1351`, `Z.1362-2`.
    pub fn render(&self) -> String {
        format!(
            "{}.{}",
            self.series.as_deref().unwrap_or(""),
            self.code.render()
        )
    }

    /// The combined row: `{ series, number, subseries?, parts?,
    /// series_suffix?, series_suffix_spaced?, qualifier?, qualifier_glued? }`.
    fn to_hash(&self) -> Value {
        let mut row = Map::new();
        row.insert(
            "series".into(),
            self.series.clone().unwrap_or_default().into(),
        );
        row.insert("number".into(), self.code.number.clone().into());
        if let Some(subseries) = &self.code.subseries {
            row.insert("subseries".into(), subseries.clone().into());
        }
        if !self.code.parts.is_empty() {
            row.insert(
                "parts".into(),
                Value::Array(
                    self.code
                        .parts
                        .iter()
                        .map(|part| part.clone().into())
                        .collect(),
                ),
            );
        }
        if let Some(series_suffix) = &self.code.series_suffix {
            row.insert("series_suffix".into(), series_suffix.clone().into());
            if self.code.series_suffix_spaced {
                row.insert("series_suffix_spaced".into(), Value::Bool(true));
            }
        }
        if let Some(qualifier) = &self.code.qualifier {
            row.insert("qualifier".into(), qualifier.clone().into());
            if self.code.qualifier_glued {
                row.insert("qualifier_glued".into(), Value::Bool(true));
            }
        }
        Value::Object(row)
    }

    fn from_hash(row: &Value) -> Option<Self> {
        let number = match row.get("number") {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(value)) => value.to_string(),
            _ => return None,
        };
        Some(Self {
            series: optional_hash_str(row, "series").map(str::to_string),
            code: ItuCode {
                imp_marker: None,
                number,
                series_suffix: optional_hash_str(row, "series_suffix").map(str::to_string),
                series_suffix_spaced: row.get("series_suffix_spaced") == Some(&Value::Bool(true)),
                subseries: optional_hash_str(row, "subseries").map(str::to_string),
                parts: string_list(row, "parts"),
                qualifier: optional_hash_str(row, "qualifier").map(str::to_string),
                qualifier_glued: row.get("qualifier_glued") == Some(&Value::Bool(true)),
            },
        })
    }
}

/// An ITU date: a year, an optional month and — only on a printed
/// bulletin date (`15.III.2016`) — a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItuDate {
    /// The year (`1993`, `2024`).
    pub year: String,
    /// The two-digit month (`11`, `03`).
    pub month: Option<String>,
    /// The two-digit day; only the Operational Bulletin's printed date
    /// sets it, so it is the marker of that spelling.
    pub day: Option<String>,
}

impl ItuDate {
    /// The ` (MM/YYYY)` / ` (YYYY)` suffix every dated ITU type but the
    /// bulletin prints.
    fn suffix(&self) -> String {
        match &self.month {
            Some(month) => format!(" ({month}/{})", self.year),
            None => format!(" ({})", self.year),
        }
    }

    /// The date's URN segment: `MM/YYYY`, or the bare year.
    fn urn_segment(&self) -> String {
        match &self.month {
            Some(month) => format!("{month}/{}", self.year),
            None => self.year.clone(),
        }
    }

    /// The date's URN segment with the bulletin's day in front
    /// (`15/03/2016`) — the day is in the reference's `==`, so it reaches
    /// the URN too.
    fn urn_segment_with_day(&self) -> String {
        match (&self.day, &self.month) {
            (Some(day), Some(month)) => format!("{day}/{month}/{}", self.year),
            _ => self.urn_segment(),
        }
    }

    fn to_hash(&self, object: &mut Map<String, Value>) {
        object.insert("year".into(), self.year.clone().into());
        if let Some(month) = &self.month {
            object.insert("month".into(), month.clone().into());
        }
        if let Some(day) = &self.day {
            object.insert("day".into(), day.clone().into());
        }
    }

    /// The `year` / `month` columns of a supplement or a wrapper row (no
    /// document carries a day through this path).
    fn year_month_to_hash(&self, object: &mut Map<String, Value>) {
        object.insert("year".into(), self.year.clone().into());
        if let Some(month) = &self.month {
            object.insert("month".into(), month.clone().into());
        }
    }

    fn from_hash(hash: &Value) -> Option<Self> {
        let year = match hash.get("year") {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(value)) => value.to_string(),
            _ => return None,
        };
        Some(Self {
            year,
            month: optional_hash_str(hash, "month").map(str::to_string),
            day: optional_hash_str(hash, "day").map(str::to_string),
        })
    }

    fn from_hash_year_month(hash: &Value) -> Option<Self> {
        Self::from_hash(hash).map(|date| Self { day: None, ..date })
    }
}

/// The common-text twin: another flavor's identifier printed after a `|`
/// (`ITU-T G.711 | ISO/IEC 13818-1:2022`). The reference stores the parsed
/// cross-flavor identifier and serializes its own flat hash, so the port
/// carries that hash beside the printed spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItuTwin {
    /// The twin's canonical human form.
    pub human: String,
    /// The twin's canonical hash (its own flavor's `_type`-tagged record).
    pub hash: Value,
}

// ---------------------------------------------------------------------------
// Classes
// ---------------------------------------------------------------------------

/// What concrete ITU class an identifier belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItuKind {
    /// An ITU Recommendation (`ITU-T G.711`).
    Recommendation,
    /// An ITU-R Report (`Report ITU-R BT.2020-1`) — a publication series
    /// that numbers independently of the Recommendations.
    Report,
    /// An ITU-R Resolution (`Resolution ITU-R 1-9`).
    Resolution,
    /// An ITU Handbook (`ITU-R 23.HDB`).
    Handbook,
    /// A special publication — today the Operational Bulletin
    /// (`ITU OB No. 1096`), which never carries a sector.
    SpecialPublication,
    /// The Radio Regulations (`ITU-R RR`).
    RadioRegulations,
    /// A study-group contribution / temporary document
    /// (`ITU-R SG17-C1000`).
    Contribution,
    /// A study-group Question (`ITU-R 234-1/7:`, `ITU-R S.[4/BL/2]:`).
    Question,
    /// A combined (joint) recommendation (`ITU-T G.780/Y.1351`).
    Combined,
    /// A supplement (`Suppl.`).
    Supplement,
    /// An amendment (`Amd.`).
    Amendment,
    /// An addendum (`Add.`).
    Addendum,
    /// An errata (`Err.`).
    Errata,
    /// A corrigendum (`Cor.`, or ITU's own `Technical Cor.`).
    Corrigendum,
    /// A labelled annex of a Recommendation (`ITU-T A.23 Annex A`).
    AnnexOfRecommendation,
    /// A labelled appendix of a Recommendation (`ITU-T G.101 App. I`).
    AppendixOfRecommendation,
    /// The label-less `Annex to ITU OB No. 1000`.
    Annex,
}

use ItuKind::*;

impl ItuKind {
    /// The shared `_type` prefix every itu tag carries (the conformance
    /// router's dispatch arm matches on it).
    pub const KIND_PREFIX: &'static str = "pubid:itu:";

    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            Recommendation => "pubid:itu:recommendation",
            Report => "pubid:itu:report",
            Resolution => "pubid:itu:resolution",
            Handbook => "pubid:itu:handbook",
            SpecialPublication => "pubid:itu:special-publication",
            RadioRegulations => "pubid:itu:radio-regulations",
            Contribution => "pubid:itu:contribution",
            Question => "pubid:itu:question",
            Combined => "pubid:itu:combined-identifier",
            Supplement => "pubid:itu:supplement",
            Amendment => "pubid:itu:amendment",
            Addendum => "pubid:itu:addendum",
            Errata => "pubid:itu:errata",
            Corrigendum => "pubid:itu:corrigendum",
            AnnexOfRecommendation => "pubid:itu:annex-of-recommendation",
            AppendixOfRecommendation => "pubid:itu:appendix-of-recommendation",
            Annex => "pubid:itu:annex",
        }
    }

    fn from_type_tag(tag: &str) -> Option<Self> {
        [
            Recommendation,
            Report,
            Resolution,
            Handbook,
            SpecialPublication,
            RadioRegulations,
            Contribution,
            Question,
            Combined,
            Supplement,
            Amendment,
            Addendum,
            Errata,
            Corrigendum,
            AnnexOfRecommendation,
            AppendixOfRecommendation,
            Annex,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// The five `Supplement` subclasses (`Suppl.` / `Amd.` / `Add.` /
    /// `Err.` / `Cor.`): they differ only in the label they print.
    fn is_supplement(self) -> bool {
        matches!(
            self,
            Supplement | Amendment | Addendum | Errata | Corrigendum
        )
    }

    /// The supplement's canonical label, period included (the parser also
    /// accepts the period-less input, which normalizes here).
    fn supplement_label(self, technical: bool) -> &'static str {
        match self {
            Supplement => "Suppl.",
            Amendment => "Amd.",
            Addendum => "Add.",
            Errata => "Err.",
            // ITU's own spelling on 158 crawled records: a distinct printed
            // identifier from a plain `Cor. 1`.
            Corrigendum if technical => "Technical Cor.",
            Corrigendum => "Cor.",
            _ => "",
        }
    }

    /// Whether the class carries the flat single-document serialization
    /// (the reference's `StandardSerialization` block).
    fn is_standard_serialized(self) -> bool {
        matches!(
            self,
            Recommendation
                | Report
                | Resolution
                | Handbook
                | SpecialPublication
                | RadioRegulations
                | Contribution
                | Question
                | Combined
        )
    }
}

/// An ITU identifier of any of the 17 classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItuIdentifier {
    /// The concrete class (drives `_type`, the render and the URN layout).
    pub kind: ItuKind,
    /// The sector letter (`T` / `R` / `D`); never present on an
    /// Operational Bulletin — it is an org-level publication.
    pub sector: Option<String>,
    /// The series letter(s) (`G`, `BT`, `SG17`); `RR` for the Radio
    /// Regulations, which has no document number.
    pub series: Option<String>,
    /// The document code (number, subseries, parts and the suffix faces).
    pub code: Option<ItuCode>,
    /// The publication date.
    pub date: Option<ItuDate>,
    /// The document's own language (the single-letter code).
    pub language: Option<String>,
    /// The `(V14)` revision marker, distinct from the publication date.
    pub version: Option<String>,
    /// The literal `series` word of a series group
    /// (`ITU-T E.1100 series Suppl. 1`).
    pub series_word: bool,
    /// A series-code document joins its series with a dash
    /// (`ITU-T EMC-5`, `ITU-T SEC-QKD`).
    pub series_dash: bool,
    /// The machine-readable attachment of a Recommendation
    /// (`ITU-T H.350 attachment`).
    pub attachment: bool,
    /// The upper bound of a range published as one document
    /// (`Q.139` of `ITU-T Q.120-Q.139`).
    pub range_end: Option<String>,
    /// The common-text twin after a `|`.
    pub common_text_twin: Option<ItuTwin>,
    /// The study group a Question is assigned to.
    pub study_group: Option<String>,
    /// The question's `/BL` segment.
    pub has_bl: bool,
    /// The question's surrounding brackets (`S.[4/BL/2]`).
    pub bracketed: bool,
    /// The question's trailing colon.
    pub has_colon: bool,
    /// The additional designations of a combined recommendation.
    pub combined: Vec<ItuDesignation>,
    /// The document this one supplements or wraps.
    pub base: Option<Box<ItuIdentifier>>,
    /// A supplement's ordinal, or an annex's / appendix's label.
    pub number: Option<String>,
    /// A supplement's ordinal was printed glued (`Suppl.1`).
    pub number_glued: bool,
    /// A supplement is joined to the preceding one by `/`
    /// (`Amd. 1/Technical Cor. 1`).
    pub slash_joined: bool,
    /// A corrigendum is ITU's `Technical Cor.`.
    pub technical: bool,
    /// An appendix's companion artefact (`App. II test vectors`).
    pub material: Option<String>,
}

/// An empty identifier of the class — every attribute at its default.
impl ItuIdentifier {
    fn empty(kind: ItuKind) -> Self {
        Self {
            kind,
            sector: None,
            series: None,
            code: None,
            date: None,
            language: None,
            version: None,
            series_word: false,
            series_dash: false,
            attachment: false,
            range_end: None,
            common_text_twin: None,
            study_group: None,
            has_bl: false,
            bracketed: false,
            has_colon: false,
            combined: Vec::new(),
            base: None,
            number: None,
            number_glued: false,
            slash_joined: false,
            technical: false,
            material: None,
        }
    }

    /// Parse an input through the vendored artifact and run the reference's
    /// builder cast over the bound captures.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = itu_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, &normalize_whitespace(input))?;
        Self::build_tree(&bound_tree(&bound))
    }

    /// The origin document: walks `base` (a supplement keys on the document
    /// it supplements; a plain document is its own root).
    pub fn root(&self) -> &ItuIdentifier {
        match &self.base {
            Some(base) => base.root(),
            None => self,
        }
    }

    // --- renders ----------------------------------------------------------

    /// The canonical human.
    pub fn to_human(&self) -> String {
        // The five supplement types render through `render_supplement`
        // alone: the reference's `to_s` override on `Supplement` does not
        // add the language suffix or the common-text twin.
        if self.kind.is_supplement() {
            return self.render_supplement();
        }
        let mut result = self.render_base();
        result.push_str(&self.render_language_suffix());
        result.push_str(&self.render_twin_suffix());
        result
    }

    /// `ITU-T …-E`: only the canonical single-letter language codes render
    /// a suffix (a language with no mapping gets none).
    fn render_language_suffix(&self) -> String {
        match &self.language {
            Some(language) if LANGUAGE_LETTERS.contains(&language.as_str()) => {
                format!("-{language}")
            }
            _ => String::new(),
        }
    }

    /// ` | ISO/IEC 13818-1:2022`.
    fn render_twin_suffix(&self) -> String {
        match &self.common_text_twin {
            Some(twin) => format!(" | {}", twin.human),
            None => String::new(),
        }
    }

    /// The ` (MM/YYYY)` / ` (YYYY)` date suffix.
    fn date_suffix(&self) -> String {
        self.date.as_ref().map(ItuDate::suffix).unwrap_or_default()
    }

    /// The class's print form without the language suffix and the twin
    /// (the wrapper classes compose this, so a co-designation or an annex
    /// label survives being wrapped).
    fn render_base(&self) -> String {
        match self.kind {
            Report => format!("Report {}", self.render_designation()),
            Resolution => format!("Resolution {}", self.render_designation()),
            Handbook => {
                let mut result = format!(
                    "ITU-{} {}.HDB",
                    self.sector.as_deref().unwrap_or(""),
                    self.code
                        .as_ref()
                        .map(|code| code.number.as_str())
                        .unwrap_or("")
                );
                result.push_str(&self.date_suffix());
                result
            }
            // An Operational Bulletin is an org-level publication: it never
            // prints a sector, whatever spelling the input used.
            SpecialPublication => {
                let mut result = format!(
                    "ITU {} No. {}",
                    self.series.as_deref().unwrap_or(""),
                    self.code
                        .as_ref()
                        .map(|code| code.number.as_str())
                        .unwrap_or("")
                );
                result.push_str(&self.render_ob_date());
                result
            }
            RadioRegulations => {
                let mut result = format!(
                    "ITU-{} {}",
                    self.sector.as_deref().unwrap_or(""),
                    self.series.as_deref().unwrap_or("")
                );
                result.push_str(&self.date_suffix());
                result
            }
            Contribution => format!(
                "ITU-{} {}-C{}",
                self.sector.as_deref().unwrap_or(""),
                self.series.as_deref().unwrap_or(""),
                self.code
                    .as_ref()
                    .map(|code| code.number.as_str())
                    .unwrap_or("")
            ),
            Question => {
                let mut result = format!("ITU-{}", self.sector.as_deref().unwrap_or(""));
                match &self.series {
                    Some(series) => result.push_str(&format!(" {series}.")),
                    None => result.push(' '),
                }
                if self.bracketed {
                    result.push('[');
                }
                result.push_str(
                    &self
                        .code
                        .as_ref()
                        .map(|code| code.render())
                        .unwrap_or_default(),
                );
                if self.has_bl {
                    result.push_str("/BL");
                }
                result.push_str(&format!("/{}", self.study_group.as_deref().unwrap_or("")));
                if self.bracketed {
                    result.push(']');
                }
                if self.has_colon {
                    result.push(':');
                }
                result
            }
            Combined => {
                let mut result = format!("ITU-{}", self.sector.as_deref().unwrap_or(""));
                let join = if self.series_dash { "-" } else { "." };
                let code = self
                    .code
                    .as_ref()
                    .map(|code| code.render())
                    .unwrap_or_default();
                match &self.series {
                    Some(series) => result.push_str(&format!(" {series}{join}{code}")),
                    None => result.push_str(&format!(" {code}")),
                }
                if let Some(range_end) = &self.range_end {
                    result.push_str(&format!("-{range_end}"));
                }
                if !self.combined.is_empty() {
                    let designations = self
                        .combined
                        .iter()
                        .map(ItuDesignation::render)
                        .collect::<Vec<_>>()
                        .join("/");
                    result.push_str(&format!("/{designations}"));
                }
                result.push_str(&self.render_markers());
                result.push_str(&self.date_suffix());
                result
            }
            AnnexOfRecommendation => {
                let head = self
                    .base
                    .as_deref()
                    .map(|base| base.render_base())
                    .unwrap_or_default();
                format!(
                    "{head} Annex {}{}",
                    self.number.as_deref().unwrap_or(""),
                    self.date_suffix()
                )
            }
            AppendixOfRecommendation => {
                let head = self
                    .base
                    .as_deref()
                    .map(|base| base.render_base())
                    .unwrap_or_default();
                let mut result = format!("{head} App. {}", self.number.as_deref().unwrap_or(""));
                if let Some(material) = &self.material {
                    result.push_str(&format!(" {material}"));
                }
                result.push_str(&self.date_suffix());
                result
            }
            Annex => format!(
                "Annex to {}",
                self.base
                    .as_deref()
                    .map(|base| base.render_base())
                    .unwrap_or_default()
            ),
            _ => self.render_designation(),
        }
    }

    /// The default `ITU-<sector> <series><join><code>` designation with its
    /// markers and its date.
    fn render_designation(&self) -> String {
        let mut result = format!("ITU-{}", self.sector.as_deref().unwrap_or(""));
        match (&self.series, &self.code) {
            (Some(series), Some(code)) => {
                let join = if self.series_dash { "-" } else { "." };
                result.push_str(&format!(" {series}{join}{}", code.render()));
            }
            (Some(series), None) => result.push_str(&format!(" {series}")),
            (None, code) => result.push_str(&format!(
                " {}",
                code.as_ref().map(ItuCode::render).unwrap_or_default()
            )),
        }
        if let Some(range_end) = &self.range_end {
            result.push_str(&format!("-{range_end}"));
        }
        result.push_str(&self.render_markers());
        result.push_str(&self.date_suffix());
        result
    }

    /// The ` series` / ` attachment` / ` (V##)` markers, in print order.
    fn render_markers(&self) -> String {
        let mut result = String::new();
        if self.series_word {
            result.push_str(" series");
        }
        if self.attachment {
            result.push_str(" attachment");
        }
        if let Some(version) = &self.version {
            result.push_str(&format!(" (V{version})"));
        }
        result
    }

    /// A bulletin's date: ` (MM/YYYY)`, ` (YYYY)`, or the printed
    /// ` - 15.III.2016` form (the only spelling that sets a day).
    fn render_ob_date(&self) -> String {
        let Some(date) = &self.date else {
            return String::new();
        };
        match (&date.day, &date.month) {
            (Some(day), Some(month)) => {
                let roman = month
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| ROMAN_MONTHS.get(index.checked_sub(1)?))
                    .copied()
                    .unwrap_or("");
                format!(" - {}.{}.{}", pad2(day), roman, date.year)
            }
            (None, Some(month)) => format!(" ({}/{})", pad2(month), date.year),
            _ => format!(" ({})", date.year),
        }
    }

    /// `render_supplement`: `<base> <label> <ordinal><date>` — or, for the
    /// base-less series-only form (`ITU-T H Suppl. 1`),
    /// `ITU-<sector> <series> <label> <ordinal><date>`.
    fn render_supplement(&self) -> String {
        let mut result = match &self.base {
            Some(base) => base.to_human(),
            None => format!("ITU-{}", self.sector.as_deref().unwrap_or("")),
        };
        if self.base.is_none() {
            if let Some(series) = &self.series {
                result.push_str(&format!(" {series}"));
                if self.series_word {
                    result.push_str(" series");
                }
            }
        }
        result.push_str(if self.slash_joined { "/" } else { " " });
        result.push_str(self.kind.supplement_label(self.technical));
        if !self.number_glued {
            result.push(' ');
        }
        result.push_str(self.number.as_deref().unwrap_or(""));
        result.push_str(&self.date_suffix());
        result
    }

    // --- URN --------------------------------------------------------------

    /// The `urn:itu:` URN. The convention defines no supplement *type* and
    /// no version segment, so `Amd. 1` and `Cor. 1` of one base share a URN
    /// and `(V13)`/`(V14)` share one too.
    pub fn to_urn(&self) -> String {
        match self.kind {
            Annex => match &self.base {
                Some(base) => format!("{}:annex", base.to_urn()),
                None => "urn:itu:annex".to_string(),
            },
            AnnexOfRecommendation | AppendixOfRecommendation => {
                let label = if self.kind == AnnexOfRecommendation {
                    "annex"
                } else {
                    "appendix"
                };
                let mut segments = vec![
                    self.base
                        .as_deref()
                        .map(ItuIdentifier::to_urn)
                        .unwrap_or_else(|| "urn:itu".to_string()),
                    label.to_string(),
                    self.number.as_deref().unwrap_or("").to_lowercase(),
                ];
                // Without this the test-vector record and the appendix
                // itself would share a URN.
                if let Some(material) = &self.material {
                    segments.push(
                        material
                            .to_lowercase()
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric())
                            .collect(),
                    );
                }
                if let Some(date) = &self.date {
                    segments.push(date.urn_segment());
                }
                segments.join(":")
            }
            _ if self.kind.is_supplement() => self.supplement_urn(),
            _ => self.base_urn(),
        }
    }

    /// `generate_base_urn`: the sector (or the `itu` segment for a
    /// sector-less bulletin), the type word of the independently-numbered
    /// series, the designation and its identity-bearing markers, the date
    /// and the language.
    fn base_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "itu".to_string()];
        match &self.sector {
            Some(sector) => parts.push(sector.to_lowercase()),
            None => parts.push("itu".to_string()),
        }
        if self.kind == Report {
            parts.push("report".to_string());
        }
        if self.kind == Resolution {
            parts.push("resolution".to_string());
        }
        if let Some(series) = &self.series {
            if let Some(code) = &self.code {
                // A series-code document joins with a dash: `EMC.5` would be
                // ambiguous with a hypothetical `ITU-T EMC.5`.
                let join = if self.series_dash { "-" } else { "." };
                parts.push(format!("{series}{join}{}", code.compact_s()));
            } else {
                parts.push(series.clone());
            }
        } else if let Some(code) = &self.code {
            parts.push(code.compact_s());
        }
        if self.series_word {
            parts.push("series".to_string());
        }
        if self.attachment {
            parts.push("attachment".to_string());
        }
        if let Some(range_end) = &self.range_end {
            parts.push(format!("to-{range_end}"));
        }
        if let Some(date) = &self.date {
            parts.push(date.urn_segment_with_day());
        }
        if let Some(language) = &self.language {
            parts.push(language.to_lowercase());
        }
        parts.join(":")
    }

    /// `generate_supplement_urn`: the base's URN segments, then the
    /// supplement's ordinal and its own date. An annex/appendix base holds
    /// its identity in *its* base, so it goes through its own `to_urn`
    /// rather than the flat base render.
    fn supplement_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "itu".to_string()];
        match self.base.as_deref() {
            Some(base) => {
                let nested_wrapper =
                    matches!(base.kind, AnnexOfRecommendation | AppendixOfRecommendation);
                let base_urn = if nested_wrapper {
                    base.to_urn()
                } else {
                    base.base_urn()
                };
                let base_part = base_urn
                    .strip_prefix("urn:itu:")
                    .unwrap_or(base_urn.as_str());
                parts.extend(base_part.split(':').map(str::to_string));
            }
            None => {
                // A base-less supplement's whole identity is sector +
                // series, so the series-group word belongs here too.
                if let Some(sector) = &self.sector {
                    parts.push(sector.to_lowercase());
                }
                if let Some(series) = &self.series {
                    if let Some(code) = &self.code {
                        parts.push(format!("{series}.{}", code.compact_s()));
                    } else {
                        parts.push(series.clone());
                    }
                }
                if self.series_word {
                    parts.push("series".to_string());
                }
            }
        }
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if let Some(date) = &self.date {
            parts.push(date.urn_segment());
        }
        parts.join(":")
    }

    // --- canonical hash ---------------------------------------------------

    /// The canonical hash: `_type` first, then the flat columns the class
    /// declares. Every default-valued attribute is absent, so the hash is a
    /// pure function of the identifier's values.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if self.kind.is_standard_serialized() {
            self.standard_to_hash(&mut object);
        } else {
            match self.kind {
                AnnexOfRecommendation => {
                    self.wrapper_to_hash(&mut object);
                }
                AppendixOfRecommendation => {
                    self.wrapper_to_hash(&mut object);
                    if let Some(material) = &self.material {
                        object.insert("material".into(), material.clone().into());
                    }
                }
                Annex => {
                    self.base_to_hash(&mut object);
                    self.language_to_hash(&mut object);
                    self.twin_to_hash(&mut object);
                }
                _ => self.supplement_to_hash(&mut object),
            }
        }
        Value::Object(object)
    }

    /// The `StandardSerialization` block: the single-document columns.
    fn standard_to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(sector) = &self.sector {
            object.insert("sector".into(), sector.clone().into());
        }
        if let Some(series) = &self.series {
            object.insert("series".into(), series.clone().into());
        }
        if let Some(code) = &self.code {
            code.to_hash(object);
        }
        if self.series_word {
            object.insert("series_word".into(), Value::Bool(true));
        }
        if self.series_dash {
            object.insert("series_dash".into(), Value::Bool(true));
        }
        if self.attachment {
            object.insert("attachment".into(), Value::Bool(true));
        }
        if let Some(range_end) = &self.range_end {
            object.insert("range_end".into(), range_end.clone().into());
        }
        if let Some(version) = &self.version {
            object.insert("version".into(), version.clone().into());
        }
        if let Some(date) = &self.date {
            date.to_hash(object);
        }
        self.language_to_hash(object);
        self.twin_to_hash(object);
        if self.kind == Question {
            if let Some(study_group) = &self.study_group {
                object.insert("study_group".into(), study_group.clone().into());
            }
            if self.has_bl {
                object.insert("has_bl".into(), Value::Bool(true));
            }
            if self.bracketed {
                object.insert("bracketed".into(), Value::Bool(true));
            }
            if self.has_colon {
                object.insert("has_colon".into(), Value::Bool(true));
            }
        }
        if self.kind == Combined && !self.combined.is_empty() {
            object.insert(
                "combined".into(),
                Value::Array(self.combined.iter().map(ItuDesignation::to_hash).collect()),
            );
        }
    }

    /// The `Supplement` block: the ordinal, its own date, the nested base
    /// and — only for the base-less series-only form, where they are the
    /// document's whole identity — sector/series/series_word. A supplement
    /// deliberately does not serialize its `language` (the reference's block
    /// carries no such map).
    fn supplement_to_hash(&self, object: &mut Map<String, Value>) {
        if self.base.is_none() {
            if let Some(sector) = &self.sector {
                object.insert("sector".into(), sector.clone().into());
            }
            if let Some(series) = &self.series {
                object.insert("series".into(), series.clone().into());
            }
            if self.series_word {
                object.insert("series_word".into(), Value::Bool(true));
            }
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if self.number_glued {
            object.insert("number_glued".into(), Value::Bool(true));
        }
        if self.slash_joined {
            object.insert("slash_joined".into(), Value::Bool(true));
        }
        if self.technical {
            object.insert("technical".into(), Value::Bool(true));
        }
        if let Some(date) = &self.date {
            date.year_month_to_hash(object);
        }
        self.base_to_hash(object);
        self.twin_to_hash(object);
    }

    /// The annex/appendix block: the label, its own date, the nested base
    /// and its language — sector/series/code belong to the base and are
    /// deliberately not re-emitted.
    fn wrapper_to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(date) = &self.date {
            date.year_month_to_hash(object);
        }
        self.base_to_hash(object);
        self.language_to_hash(object);
        self.twin_to_hash(object);
    }

    fn base_to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
    }

    fn language_to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(language) = &self.language {
            object.insert("language".into(), language.clone().into());
        }
    }

    fn twin_to_hash(&self, object: &mut Map<String, Value>) {
        if let Some(twin) = &self.common_text_twin {
            object.insert("common_text_twin".into(), twin.hash.clone());
        }
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(ItuKind::from_type_tag)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown itu _type {:?}", hash.get("_type")),
            })?;
        let mut identifier = Self::empty(kind);
        identifier.base = match hash.get("base").filter(|base| !base.is_null()) {
            Some(base) => Some(Box::new(ItuIdentifier::from_hash(base)?)),
            None => None,
        };
        if kind.is_standard_serialized() {
            identifier.sector = optional_hash_str(hash, "sector").map(str::to_string);
            identifier.series = optional_hash_str(hash, "series").map(str::to_string);
            identifier.code = ItuCode::from_hash(hash);
            identifier.series_word = hash.get("series_word") == Some(&Value::Bool(true));
            identifier.series_dash = hash.get("series_dash") == Some(&Value::Bool(true));
            identifier.attachment = hash.get("attachment") == Some(&Value::Bool(true));
            identifier.range_end = optional_hash_str(hash, "range_end").map(str::to_string);
            identifier.version = optional_hash_str(hash, "version").map(str::to_string);
            identifier.date = ItuDate::from_hash(hash);
            identifier.language = optional_hash_str(hash, "language").map(str::to_string);
            identifier.common_text_twin = twin_from_hash(hash);
            if kind == Question {
                identifier.study_group = optional_hash_str(hash, "study_group").map(str::to_string);
                identifier.has_bl = hash.get("has_bl") == Some(&Value::Bool(true));
                identifier.bracketed = hash.get("bracketed") == Some(&Value::Bool(true));
                identifier.has_colon = hash.get("has_colon") == Some(&Value::Bool(true));
            }
            if kind == Combined {
                identifier.combined = hash
                    .get("combined")
                    .and_then(Value::as_array)
                    .map(|rows| rows.iter().filter_map(ItuDesignation::from_hash).collect())
                    .unwrap_or_default();
            }
            // The bulletin is org-level: a legacy row's `sector` is dropped
            // on read, exactly as the reference's setter drops it.
            if kind == SpecialPublication {
                identifier.sector = None;
            }
            return Ok(identifier);
        }
        match kind {
            Annex => {
                identifier.language = optional_hash_str(hash, "language").map(str::to_string);
                identifier.common_text_twin = twin_from_hash(hash);
            }
            AnnexOfRecommendation | AppendixOfRecommendation => {
                identifier.number = optional_hash_str(hash, "number").map(str::to_string);
                identifier.material = optional_hash_str(hash, "material").map(str::to_string);
                identifier.date = ItuDate::from_hash_year_month(hash);
                identifier.language = optional_hash_str(hash, "language").map(str::to_string);
                identifier.common_text_twin = twin_from_hash(hash);
            }
            _ => {
                identifier.number = Some(hash_str(hash, "number")?.to_string());
                identifier.number_glued = hash.get("number_glued") == Some(&Value::Bool(true));
                identifier.slash_joined = hash.get("slash_joined") == Some(&Value::Bool(true));
                identifier.technical = hash.get("technical") == Some(&Value::Bool(true));
                identifier.date = ItuDate::from_hash_year_month(hash);
                identifier.common_text_twin = twin_from_hash(hash);
                if identifier.base.is_none() {
                    identifier.sector = optional_hash_str(hash, "sector").map(str::to_string);
                    identifier.series = optional_hash_str(hash, "series").map(str::to_string);
                    identifier.series_word = hash.get("series_word") == Some(&Value::Bool(true));
                    identifier.code = ItuCode::from_hash(hash);
                }
            }
        }
        Ok(identifier)
    }
}

// ---------------------------------------------------------------------------
// The bound tree → the builder
// ---------------------------------------------------------------------------

/// A normalized bound subtree: the span-wrapped capture leaves scalarized,
/// the null-valued members dropped.
type Tree = Map<String, Value>;

/// The artifact's bound map → the builder tree (the ieee builder's
/// `artifact_to_tree` shape: strip the span wrappers, fold a top-level
/// capture array, drop the null-valued members).
fn bound_tree(bound: &Value) -> Tree {
    let normalized = normalize_shape(bound);
    let folded = match normalized {
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            }
            Value::Object(merged)
        }
        other => other,
    };
    drop_nulls(&folded).as_object().cloned().unwrap_or_default()
}

/// The span-wrapped capture leaves scalarize (`{value, offset, …}` → the
/// captured text).
fn normalize_shape(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(normalize_shape).collect()),
        Value::Object(object) => {
            let is_leaf =
                object.get("offset").is_some() && object.get("value").is_some_and(Value::is_string);
            if is_leaf {
                return object["value"].clone();
            }
            let mut out = Tree::new();
            for (key, value) in object {
                out.insert(key.clone(), normalize_shape(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// The null-valued members drop.
fn drop_nulls(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(drop_nulls).collect()),
        Value::Object(object) => {
            let mut out = Tree::new();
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

/// A member's capture text.
fn text(tree: &Tree, key: &str) -> Option<String> {
    tree.get(key).and_then(capture_str).map(str::to_string)
}

/// A raw subtree as a tree (an absent or non-object node is empty; a
/// capture array folds into one map, like the top-level bound).
fn subtree(node: &Value) -> Tree {
    match node {
        Value::Object(object) => object.clone(),
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            }
            merged
        }
        _ => Tree::new(),
    }
}

/// The members of an array-valued capture (a single value wraps).
fn list(node: &Value) -> Vec<Value> {
    match node {
        Value::Array(items) => items.clone(),
        Value::Null => Vec::new(),
        other => vec![other.clone()],
    }
}

/// The dash parts of a code: `parts[].part` at the top level,
/// `d_parts[].d_part` inside a combined designation (the reference's
/// `extract_parts`). The single-object spelling wraps into the list.
fn extract_parts(node: Option<&Value>, key: &str) -> Vec<String> {
    let Some(node) = node else {
        return Vec::new();
    };
    let part = |element: &Value| -> Option<String> {
        match element {
            Value::Object(_) => element.get(key).and_then(capture_str),
            Value::String(text) => Some(text.as_str()),
            _ => None,
        }
        .map(str::to_string)
    };
    match node {
        Value::Array(items) => items.iter().filter_map(part).collect(),
        Value::Object(_) => part(node).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// A string array column (`parts: ["1", "2"]`).
fn string_list(hash: &Value, field: &str) -> Vec<String> {
    hash.get(field)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    Value::String(text) => Some(text.clone()),
                    Value::Number(number) => Some(number.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

impl ItuIdentifier {
    /// The builder's dispatch, in the reference's exact order: `annex_to`
    /// → the supplement check → the annex / appendix labels → the
    /// Operational Bulletin → the Radio Regulations → the handbook → the
    /// Question → the contribution → the combined / report / resolution /
    /// recommendation fallthrough.
    fn build_tree(tree: &Tree) -> Result<Self> {
        // "Annex to ITU OB No. 1000" — wraps a Special Publication base and
        // inherits its language.
        if let Some(inner) = tree.get("annex_to") {
            let inner = subtree(inner);
            let mut identifier = Self::empty(Annex);
            identifier.base = Some(Box::new(build_special_publication(&inner)?));
            identifier.language = text(&inner, "language").map(|l| normalize_language(&l));
            return Ok(identifier);
        }

        let twin = parse_common_text_twin(tree.get("common_text_twin"));

        // The supplement check comes BEFORE the annex/appendix branches: the
        // bound map hoists a nested annex label to the top level, so an
        // annex-first dispatch would build the annex and drop the
        // supplement. The nested data stays intact inside the raw `base`
        // subtree, which the recursive build below reads.
        if tree.contains_key("supplement_type") {
            let mut identifier = build_supplement(tree)?;
            identifier.common_text_twin = twin;
            return Ok(identifier);
        }
        if tree.contains_key("annex_number") {
            let mut identifier = Self::empty(AnnexOfRecommendation);
            identifier.base = Some(Box::new(Self::build_tree(&subtree(
                tree.get("base").unwrap_or(&Value::Null),
            ))?));
            identifier.number = text(tree, "annex_number");
            identifier.date = date_of(tree);
            identifier.language = text(tree, "language").map(|l| normalize_language(&l));
            identifier.common_text_twin = twin;
            return Ok(identifier);
        }
        if tree.contains_key("appendix_number") {
            let mut identifier = Self::empty(AppendixOfRecommendation);
            identifier.base = Some(Box::new(Self::build_tree(&subtree(
                tree.get("base").unwrap_or(&Value::Null),
            ))?));
            identifier.number = text(tree, "appendix_number");
            identifier.material = text(tree, "appendix_material");
            identifier.date = date_of(tree);
            identifier.language = text(tree, "language").map(|l| normalize_language(&l));
            identifier.common_text_twin = twin;
            return Ok(identifier);
        }
        // An Operational Bulletin: the `OB` series (the `series_dash` guard
        // keeps a series-code `ITU-T OB-1` out of this branch) or the long
        // `Operational Bulletin No. …` spelling.
        if (text(tree, "series").as_deref() == Some("OB") && !tree.contains_key("series_dash"))
            || tree.contains_key("_op_bull")
        {
            let mut identifier = build_special_publication(tree)?;
            identifier.common_text_twin = twin;
            return Ok(identifier);
        }
        if tree.contains_key("radio_regulations") {
            let mut identifier = Self::empty(RadioRegulations);
            identifier.sector = text(tree, "sector");
            // "RR" is the whole designation: there is no code, so the series
            // carries it.
            identifier.series = Some("RR".to_string());
            identifier.date = date_of(tree);
            identifier.language = text(tree, "language").map(|l| normalize_language(&l));
            return Ok(identifier);
        }
        if tree.contains_key("handbook_marker") {
            let mut identifier = Self::empty(Handbook);
            identifier.sector = text(tree, "sector");
            identifier.code = Some(build_code(tree)?);
            identifier.date = date_of(tree);
            return Ok(identifier);
        }
        if tree.contains_key("study_group") {
            let mut identifier = Self::empty(Question);
            identifier.sector = text(tree, "sector");
            identifier.series = text(tree, "series");
            identifier.code = Some(build_code(tree)?);
            identifier.study_group = text(tree, "study_group");
            identifier.has_bl = tree.contains_key("has_bl");
            identifier.bracketed = tree.contains_key("bracketed");
            identifier.has_colon = tree.contains_key("question_colon");
            return Ok(identifier);
        }
        if tree.contains_key("contribution_marker") {
            let mut identifier = Self::empty(Contribution);
            identifier.sector = text(tree, "sector");
            identifier.series = text(tree, "series");
            identifier.code = Some(build_code(tree)?);
            identifier.language = text(tree, "language").map(|l| normalize_language(&l));
            return Ok(identifier);
        }

        let code = if tree.contains_key("number") {
            Some(build_code(tree)?)
        } else {
            None
        };
        let mut identifier = if tree.contains_key("combined") {
            let mut combined = Self::empty(Combined);
            combined.combined = build_designations(tree.get("combined"));
            combined
        } else if tree.contains_key("report_marker") {
            Self::empty(Report)
        } else if tree.contains_key("resolution_marker") {
            Self::empty(Resolution)
        } else {
            Self::empty(Recommendation)
        };
        identifier.sector = text(tree, "sector");
        identifier.series = text(tree, "series");
        identifier.code = code;
        identifier.date = date_of(tree);
        identifier.version = text(tree, "version");
        identifier.series_word = tree.contains_key("series_word");
        identifier.series_dash = tree.contains_key("series_dash");
        identifier.attachment = tree.contains_key("attachment");
        identifier.range_end = text(tree, "range_end");
        identifier.language = text(tree, "language").map(|l| normalize_language(&l));
        identifier.common_text_twin = twin;
        Ok(identifier)
    }
}

/// `build_code`: the code component off the flat captures. The two spacing
/// flags read a *captured separator*: the presence of `series_suffix_spaced`
/// is the spaced edition word, the ABSENCE of `qualifier_spaced` is the
/// glued qualifier letter (whose majority spelling is spaced).
fn build_code(tree: &Tree) -> Result<ItuCode> {
    let number = text(tree, "number").ok_or(Error::MissingAttribute { capture: "number" })?;
    Ok(ItuCode {
        imp_marker: text(tree, "imp_marker"),
        number,
        series_suffix: text(tree, "series_suffix"),
        series_suffix_spaced: tree.contains_key("series_suffix_spaced"),
        subseries: text(tree, "subseries"),
        parts: extract_parts(tree.get("parts"), "part"),
        qualifier: text(tree, "qualifier"),
        qualifier_glued: tree.contains_key("qualifier") && !tree.contains_key("qualifier_spaced"),
    })
}

/// The document date, when the tree captured a `year` (the reference's
/// `date = build_date(data) if data[:year]`).
fn date_of(tree: &Tree) -> Option<ItuDate> {
    tree.contains_key("year").then(|| build_date(tree))
}

/// `build_date`. The Roman month of a printed bulletin date
/// (`15.III.2016`) is stored as the two-digit month every other ITU date
/// uses; the day marks the spelling.
fn build_date(tree: &Tree) -> ItuDate {
    let month = match text(tree, "roman_month") {
        Some(roman) => ROMAN_MONTHS
            .iter()
            .position(|candidate| *candidate == roman)
            .map(|index| pad2(&(index + 1).to_string()))
            .unwrap_or_else(|| text(tree, "month").unwrap_or_default()),
        None => text(tree, "month").unwrap_or_default(),
    };
    ItuDate {
        year: text(tree, "year").unwrap_or_default(),
        month: if month.is_empty() { None } else { Some(month) },
        day: text(tree, "day"),
    }
}

/// The additional `/SERIES.CODE` designations of a combined recommendation.
/// The designation tail repeats the code-suffix shapes under `d_*` capture
/// names (the artifact's binding law: a capture name at two structural
/// depths would corrupt the primary's code), so they are read only here,
/// inside the raw subtree.
fn build_designations(node: Option<&Value>) -> Vec<ItuDesignation> {
    let Some(node) = node else {
        return Vec::new();
    };
    list(node)
        .into_iter()
        .map(|element| {
            let inner = element.get("designation").unwrap_or(&element);
            let designation = subtree(inner);
            ItuDesignation {
                series: text(&designation, "series"),
                code: ItuCode {
                    imp_marker: None,
                    number: text(&designation, "d_number").unwrap_or_default(),
                    series_suffix: text(&designation, "d_series_suffix"),
                    series_suffix_spaced: designation.contains_key("d_series_suffix_spaced"),
                    subseries: text(&designation, "d_subseries"),
                    parts: extract_parts(designation.get("d_parts"), "d_part"),
                    qualifier: text(&designation, "d_qualifier"),
                    qualifier_glued: designation.contains_key("d_qualifier")
                        && !designation.contains_key("d_qualifier_spaced"),
                },
            }
        })
        .collect()
}

/// `build_special_publication`: an Operational Bulletin never carries a
/// sector (issue #696) — the sector of the TSB spelling
/// (`ITU-T OB.1096`) is discarded here, so both spellings are one value on
/// every surface.
fn build_special_publication(tree: &Tree) -> Result<ItuIdentifier> {
    let mut identifier = ItuIdentifier::empty(SpecialPublication);
    identifier.series = Some("OB".to_string());
    if tree.contains_key("number") {
        identifier.code = Some(build_code(tree)?);
    }
    identifier.date = date_of(tree);
    identifier.language = text(tree, "language").map(|l| normalize_language(&l));
    Ok(identifier)
}

/// `build_supplement`: the base first, then the class off the type token,
/// then the supplement's own date. Sector/series/code are copied up from
/// the base's identity (reached through `root` when the base is an annex,
/// which keeps them on *its* base) — render, serialization and equality all
/// guard on `base.nil?`, so the copy only ever feeds the MR slug and the
/// base-less render.
fn build_supplement(tree: &Tree) -> Result<ItuIdentifier> {
    let base = match tree.get("base") {
        Some(node) => Some(Box::new(ItuIdentifier::build_tree(&subtree(node))?)),
        None => None,
    };

    let token = text(tree, "supplement_type")
        .unwrap_or_default()
        .replace('.', "");
    let kind = match token.as_str() {
        "Amd" => Amendment,
        "Add" => Addendum,
        "Cor" => Corrigendum,
        "Err" => Errata,
        "Suppl" => Supplement,
        // The reference raises here rather than falling through to a nil
        // class: a token added to the grammar without a class must say so.
        other => {
            return Err(Error::InvalidHash {
                detail: format!("unknown itu supplement type {other:?}"),
            })
        }
    };

    let date = text(tree, "supplement_year").map(|year| ItuDate {
        year,
        month: text(tree, "supplement_month"),
        day: None,
    });

    let base_identity = base.as_deref().map(|base| {
        if base.sector.is_some() {
            base
        } else {
            base.root()
        }
    });
    // A supplement of a bulletin does not take the sector of the TSB
    // spelling either.
    let own_sector = tree.contains_key("sector")
        && !matches!(
            base_identity.map(|base| base.kind),
            Some(SpecialPublication)
        );

    let mut identifier = ItuIdentifier::empty(kind);
    identifier.sector = base_identity
        .and_then(|base| base.sector.clone())
        .or_else(|| own_sector.then(|| text(tree, "sector")).flatten());
    identifier.series = base_identity
        .and_then(|base| base.series.clone())
        .or_else(|| text(tree, "series"));
    identifier.code = base_identity.and_then(|base| base.code.clone());
    identifier.series_word = match base.as_deref() {
        Some(_) => base_identity.map(|base| base.series_word).unwrap_or(false),
        None => tree.contains_key("series_word"),
    };
    identifier.number = Some(
        text(tree, "supplement_number").ok_or(Error::MissingAttribute {
            capture: "supplement_number",
        })?,
    );
    // The captured space marks the SPACED ordinal; its absence is the glued
    // one.
    identifier.number_glued = !tree.contains_key("supplement_space");
    identifier.slash_joined = tree.contains_key("supplement_slash");
    identifier.date = date;
    identifier.language = text(tree, "language").map(|l| normalize_language(&l));
    if tree.contains_key("technical") && kind == Corrigendum {
        identifier.technical = true;
    }
    identifier.base = base;
    Ok(identifier)
}

/// `parse_common_text_twin`: the twin is another flavor's identifier
/// (`ISO/IEC …`, `IEC …`); a twin that flavor's parser rejects leaves the
/// ITU half usable rather than failing the whole parse.
fn parse_common_text_twin(node: Option<&Value>) -> Option<ItuTwin> {
    let raw = capture_str(node?)?;
    let stripped = raw.trim();
    let stripped = stripped
        .strip_prefix('|')
        .map(str::trim_start)
        .unwrap_or(stripped);
    if stripped.is_empty() {
        return None;
    }
    if stripped.starts_with("ISO") {
        crate::iso::IsoIdentifier::parse(stripped)
            .ok()
            .map(|twin| ItuTwin {
                human: twin.to_human(),
                hash: twin.to_hash(),
            })
    } else if stripped.starts_with("IEC") {
        crate::iec::IecIdentifier::parse(stripped)
            .ok()
            .map(|twin| ItuTwin {
                human: twin.to_human(),
                hash: twin.to_hash(),
            })
    } else {
        None
    }
}

/// The twin read back off a canonical hash: the nested record's `_type`
/// names the owning flavor (the reference's polymorphic router).
fn twin_from_hash(hash: &Value) -> Option<ItuTwin> {
    let nested = hash
        .get("common_text_twin")
        .filter(|twin| twin.is_object())?;
    let tag = nested.get("_type").and_then(Value::as_str)?;
    let human = if tag.starts_with(crate::iso::IsoKind::KIND_PREFIX) {
        crate::iso::IsoIdentifier::from_hash(nested)
            .ok()
            .map(|twin| twin.to_human())
    } else if tag.starts_with("pubid:iec:") {
        crate::iec::IecIdentifier::from_hash(nested)
            .ok()
            .map(|twin| twin.to_human())
    } else {
        None
    };
    Some(ItuTwin {
        human: human.unwrap_or_default(),
        hash: nested.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pinned testsuite rows behind the module's own gate: one row per
    /// class, plus the faces a class is named for.
    const CASES: &[(&str, &str, &str)] = &[
        (
            "ITU-R 01-201",
            "pubid:itu:recommendation",
            "urn:itu:r:01-201",
        ),
        (
            "ITU-T E.250 bis",
            "pubid:itu:recommendation",
            "urn:itu:t:E.250bis",
        ),
        (
            "Report ITU-R BT.2020-1 (2000)",
            "pubid:itu:report",
            "urn:itu:r:report:BT.2020-1:2000",
        ),
        (
            "Resolution ITU-R 1-9 (2023)",
            "pubid:itu:resolution",
            "urn:itu:r:resolution:1-9:2023",
        ),
        ("ITU-R 23.HDB", "pubid:itu:handbook", "urn:itu:r:23"),
        (
            "ITU OB No. 1096 - 15.III.2016",
            "pubid:itu:special-publication",
            "urn:itu:itu:OB.1096:15/03/2016",
        ),
        (
            "ITU-R RR (2020)",
            "pubid:itu:radio-regulations",
            "urn:itu:r:RR:2020",
        ),
        (
            "ITU-R SG17-C1000",
            "pubid:itu:contribution",
            "urn:itu:r:SG17.1000",
        ),
        ("ITU-R S.[4/BL/2]:", "pubid:itu:question", "urn:itu:r:S.4"),
        (
            "ITU-T E.164/I.331/Q.11 bis (11/1988)",
            "pubid:itu:combined-identifier",
            "urn:itu:t:E.164:11/1988",
        ),
        ("ITU-T H Suppl. 1", "pubid:itu:supplement", "urn:itu:t:H:1"),
        (
            "ITU-T G.729 Annex B (1996) Cor. 3 (03/2001)",
            "pubid:itu:corrigendum",
            "urn:itu:t:G.729:annex:b:1996:3:03/2001",
        ),
        (
            "ITU-T H.222.0 (1995) Technical Cor. 1 (02/1998)",
            "pubid:itu:corrigendum",
            "urn:itu:t:H.222.0:1995:1:02/1998",
        ),
        (
            "Annex to ITU OB No. 1000-F",
            "pubid:itu:annex",
            "urn:itu:itu:OB.1000:f:annex",
        ),
        (
            "ITU-T A.23 Annex A (06/2014)",
            "pubid:itu:annex-of-recommendation",
            "urn:itu:t:A.23:annex:a:06/2014",
        ),
        (
            "ITU-T G.101 App. I (05/2000)",
            "pubid:itu:appendix-of-recommendation",
            "urn:itu:t:G.101:appendix:i:05/2000",
        ),
    ];

    #[test]
    fn one_row_per_class_parses_renders_and_round_trips() {
        for (input, tag, urn) in CASES {
            let identifier = ItuIdentifier::parse(input).unwrap_or_else(|err| {
                panic!("{input} raised {err}");
            });
            assert_eq!(identifier.kind.type_tag(), *tag, "{input} class");
            assert_eq!(identifier.to_human(), *input, "{input} human");
            assert_eq!(identifier.to_urn(), *urn, "{input} urn");
            let hash = identifier.to_hash();
            let rebuilt = ItuIdentifier::from_hash(&hash).unwrap_or_else(|err| {
                panic!("{input} deserialize raised {err}");
            });
            assert_eq!(rebuilt.to_hash(), hash, "{input} round trip");
            assert_eq!(rebuilt.to_human(), *input, "{input} re-rendered");
        }
    }

    #[test]
    fn the_whitespace_peel_collapses_runs() {
        let doubled = ItuIdentifier::parse("ITU-T D.271  (10/2016)").expect("parses");
        let single = ItuIdentifier::parse("ITU-T D.271 (10/2016)").expect("parses");
        assert_eq!(doubled, single);
    }

    #[test]
    fn the_bulletin_drops_the_sector_of_the_tsb_spelling() {
        let tsb = ItuIdentifier::parse("ITU-T OB.1096 (2016)").expect("parses");
        let plain = ItuIdentifier::parse("ITU OB No. 1096 (2016)").expect("parses");
        assert_eq!(tsb.to_human(), "ITU OB No. 1096 (2016)");
        assert_eq!(tsb, plain);
        assert!(tsb.to_hash().get("sector").is_none());
    }

    #[test]
    fn a_report_and_its_same_numbered_recommendation_stay_apart() {
        let report = ItuIdentifier::parse("Report ITU-R BT.2020-1").expect("parses");
        let recommendation = ItuIdentifier::parse("ITU-R BT.2020-1").expect("parses");
        assert_eq!(report.to_urn(), "urn:itu:r:report:BT.2020-1");
        assert_eq!(recommendation.to_urn(), "urn:itu:r:BT.2020-1");
        assert_ne!(report, recommendation);
    }

    #[test]
    fn an_unknown_supplement_token_is_refused() {
        assert!(ItuIdentifier::parse("ITU-T G.711 Nonsense. 1").is_err());
    }

    /// The faces the pinned corpus does not carry, each attested against
    /// the reference gem (`Pubid::Itu.parse(...).to_hash` / `to_urn`):
    /// `<input> → <urn>` plus the canonical hash.
    fn assert_reference(input: &str, urn: &str, hash: serde_json::Value) {
        assert_reference_render(input, input, urn, hash);
    }

    /// The same, for an input whose canonical human differs from its
    /// spelling (the publication-id form normalizes).
    fn assert_reference_render(input: &str, human: &str, urn: &str, hash: serde_json::Value) {
        let identifier =
            ItuIdentifier::parse(input).unwrap_or_else(|err| panic!("{input} raised {err}"));
        assert_eq!(identifier.to_human(), human, "{input} human");
        assert_eq!(identifier.to_urn(), urn, "{input} urn");
        assert_eq!(identifier.to_hash(), hash, "{input} hash");
        let rebuilt = ItuIdentifier::from_hash(&hash)
            .unwrap_or_else(|err| panic!("{input} deserialize raised {err}"));
        assert_eq!(rebuilt.to_hash(), hash, "{input} round trip");
        assert_eq!(rebuilt.to_human(), human, "{input} re-rendered");
    }

    #[test]
    fn the_common_text_twin_carries_the_cross_flavor_record() {
        assert_reference(
            "ITU-T G.711 | ISO/IEC 13818-1:2022",
            "urn:itu:t:G.711",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "G",
                "number": "711",
                "common_text_twin": {
                    "_type": "pubid:iso:international-standard",
                    "number": "13818",
                    "part": "1",
                    "year": "2022",
                    "copublishers": ["IEC"],
                },
            }),
        );
    }

    #[test]
    fn the_version_marker_rides_between_the_code_and_the_date() {
        assert_reference(
            "ITU-T H.264 (V14) (08/2021)",
            "urn:itu:t:H.264:08/2021",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "H",
                "number": "264",
                "version": "14",
                "year": "2021",
                "month": "08",
            }),
        );
    }

    #[test]
    fn the_range_the_attachment_and_the_series_code_reach_the_urn() {
        assert_reference(
            "ITU-T Q.120-Q.139 (11/1988)",
            "urn:itu:t:Q.120:to-Q.139:11/1988",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "Q",
                "number": "120",
                "range_end": "Q.139",
                "year": "1988",
                "month": "11",
            }),
        );
        assert_reference(
            "ITU-T H.350 attachment (08/2003)",
            "urn:itu:t:H.350:attachment:08/2003",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "H",
                "number": "350",
                "attachment": true,
                "year": "2003",
                "month": "08",
            }),
        );
        assert_reference(
            "ITU-T SEC-QKD (2020)",
            "urn:itu:t:SEC-QKD:2020",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "SEC",
                "number": "QKD",
                "series_dash": true,
                "year": "2020",
            }),
        );
    }

    #[test]
    fn the_slash_joined_technical_corrigendum_nests_its_amendment() {
        assert_reference(
            "ITU-T X.680 (1994) Amd. 1/Technical Cor. 1 (12/1997)",
            "urn:itu:t:X.680:1:12/1997",
            serde_json::json!({
                "_type": "pubid:itu:corrigendum",
                "number": "1",
                "slash_joined": true,
                "year": "1997",
                "month": "12",
                "base": {
                    "_type": "pubid:itu:amendment",
                    "number": "1",
                    "base": {
                        "_type": "pubid:itu:recommendation",
                        "sector": "T",
                        "series": "X",
                        "number": "680",
                        "year": "1994",
                    },
                },
                "technical": true,
            }),
        );
    }

    #[test]
    fn the_appendix_material_and_the_publication_id() {
        assert_reference(
            "ITU-T G.101 App. II test vectors (05/2000)",
            "urn:itu:t:G.101:appendix:ii:testvectors:05/2000",
            serde_json::json!({
                "_type": "pubid:itu:appendix-of-recommendation",
                "number": "II",
                "year": "2000",
                "month": "05",
                "base": {
                    "_type": "pubid:itu:recommendation",
                    "sector": "T",
                    "series": "G",
                    "number": "101",
                },
                "material": "test vectors",
            }),
        );
        // ITU's publication-id spelling (`T-REC-<series>-<yyyymm>-<status>`):
        // the trailing status letter names the state of an edition, not the
        // edition, so it is parsed and dropped.
        assert_reference_render(
            "T-REC-T.4-200307-I",
            "ITU-T T.4 (07/2003)",
            "urn:itu:t:T.4:07/2003",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "T",
                "number": "4",
                "year": "2003",
                "month": "07",
            }),
        );
    }

    #[test]
    fn the_code_suffix_faces_stay_distinct_on_every_surface() {
        assert_reference(
            "ITU-T E.250 bis",
            "urn:itu:t:E.250bis",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "E",
                "number": "250",
                "series_suffix": "bis",
                "series_suffix_spaced": true,
            }),
        );
        assert_reference(
            "ITU-T D.502R",
            "urn:itu:t:D.502R",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "D",
                "number": "502",
                "qualifier": "R",
                "qualifier_glued": true,
            }),
        );
        assert_reference(
            "ITU-T G.Imp712",
            "urn:itu:t:G.Imp712",
            serde_json::json!({
                "_type": "pubid:itu:recommendation",
                "sector": "T",
                "series": "G",
                "imp_marker": "Imp",
                "number": "712",
            }),
        );
    }

    #[test]
    fn the_series_group_supplement_and_the_chained_supplement() {
        assert_reference(
            "ITU-T E-100 series Suppl. 2",
            "urn:itu:t:E-100:series:2",
            serde_json::json!({
                "_type": "pubid:itu:supplement",
                "sector": "T",
                "series": "E-100",
                "series_word": true,
                "number": "2",
            }),
        );
        assert_reference(
            "ITU-T G Suppl. 39 (2006) Err. 1 (08/2006)",
            "urn:itu:t:G:2006:1:08/2006",
            serde_json::json!({
                "_type": "pubid:itu:errata",
                "number": "1",
                "year": "2006",
                "month": "08",
                "base": {
                    "_type": "pubid:itu:supplement",
                    "sector": "T",
                    "series": "G",
                    "number": "39",
                    "year": "2006",
                },
            }),
        );
    }
}
