//! The jcgm flavor: the JCGM guides (the BIPM/ISO/OIML/ILAC joint
//! committee for guides in metrology), the GUM series, the numbered
//! committee meetings and the amendment / corrigendum supplements.
//!
//! The artifact binds one flat map of string captures (`publisher`,
//! `number`, `gum_number`, `date`, `supp_number`, `supp_date`,
//! `languages`, `type_with_stage`): the amendment/corrigendum base
//! wrapper capture is dropped at bake time (the bindings cannot nest),
//! so the base keeps the canonical number/date captures and the
//! supplement layer rides as `supp_number` / `supp_date`. The flavor
//! layer mirrors `Pubid::Jcgm::Builder`: `unflatten_supplement`
//! rebuilds the nested base, the class comes off the typed-stage
//! token (`Meeting` / `Amd` / `Cor` / `Corrigendum`; a bound
//! `gum_number` is the GUM guide, no token at all is the plain guide),
//! and the GUM part number folds back onto `number`.
//!
//! Five classes, one struct ([`JcgmKind`]). The date serializes FLAT
//! as `year` / `month` / `day` scalars (the gem's `year_to_kv`
//! converter trio); the publisher and the derived type / stage /
//! typed_stage never serialize (the `_type` fixes them). The typed
//! stage's `original_abbr` is equality-ignored in the reference and
//! not written at all any more (`published_typed_stage` leaves it nil
//! so `from_hash(to_hash) == parse`), which is why nothing here
//! carries it.

use serde_json::{Map, Value};

use crate::artifact::jcgm_artifact;
use crate::bound::{capture_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every jcgm tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:jcgm:";

/// The publisher every JCGM document prints (the gem's
/// `Pubid::Jcgm::PREFIXES`).
pub const PUBLISHER: &str = "JCGM";

/// The single-letter language spellings the printed faces carry
/// (`Pubid::Builder::Base::LANG_CHAR_MAP`): `E` is `en`, `F` is `fr`.
const LANG_CHAR_MAP: &[(&str, &str)] = &[
    ("R", "ru"),
    ("F", "fr"),
    ("E", "en"),
    ("A", "ar"),
    ("S", "es"),
    ("D", "de"),
];

/// The five JCGM document classes (`Pubid::Jcgm::Identifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JcgmKind {
    /// A plain numbered guide (`JCGM 100:2008`) or a named one
    /// (`JCGM GUM`, `JCGM VIM-3`).
    Guide,
    /// A GUM-series guide (`JCGM GUM-6:2020`); the part number is the
    /// `number`.
    GumGuide,
    /// A numbered committee meeting (`JCGM 17th Meeting (2012)`); the
    /// date is optional.
    Meeting,
    /// An amendment to a guide (`JCGM 100:2008/Amd 1:2026`).
    Amendment,
    /// A corrigendum, numbered (`JCGM 101:2008/Cor 1:2009`) or in the
    /// word form (`JCGM 200:2008 Corrigendum`).
    Corrigendum,
}

impl JcgmKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            JcgmKind::Guide => "pubid:jcgm:guide",
            JcgmKind::GumGuide => "pubid:jcgm:gum-guide",
            JcgmKind::Meeting => "pubid:jcgm:meeting",
            JcgmKind::Amendment => "pubid:jcgm:amendment",
            JcgmKind::Corrigendum => "pubid:jcgm:corrigendum",
        }
    }

    /// The typed stage's `type_code` the URN generator writes as the
    /// supplement marker. The guide type codes (`guide`, `gum_guide`)
    /// are implied by the number form and never appended.
    fn urn_marker(self) -> Option<&'static str> {
        match self {
            JcgmKind::Amendment => Some("amendment"),
            JcgmKind::Corrigendum => Some("corrigendum"),
            JcgmKind::Guide | JcgmKind::GumGuide | JcgmKind::Meeting => None,
        }
    }

    /// Whether the class is a supplement holding a `base`.
    pub fn is_supplement(self) -> bool {
        matches!(self, JcgmKind::Amendment | JcgmKind::Corrigendum)
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "pubid:jcgm:guide" => Some(JcgmKind::Guide),
            "pubid:jcgm:gum-guide" => Some(JcgmKind::GumGuide),
            "pubid:jcgm:meeting" => Some(JcgmKind::Meeting),
            "pubid:jcgm:amendment" => Some(JcgmKind::Amendment),
            "pubid:jcgm:corrigendum" => Some(JcgmKind::Corrigendum),
            _ => None,
        }
    }

    /// The class off the grammar's typed-stage token
    /// (`Builder#locate_identifier_klass` → `Jcgm.locate_stage` →
    /// `locate_type`): the registry indexes the abbreviations, so
    /// `Cor` and `Corrigendum` both resolve to the corrigendum.
    fn from_stage_token(token: &str) -> Result<Self> {
        match token {
            "Meeting" => Ok(JcgmKind::Meeting),
            "Amd" => Ok(JcgmKind::Amendment),
            "Cor" | "Corrigendum" => Ok(JcgmKind::Corrigendum),
            other => Err(Error::InvalidHash {
                detail: format!("Unknown type abbreviation: '{other}'"),
            }),
        }
    }
}

/// A JCGM date (`Components::Date`): the year, optionally the month
/// and the day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JcgmDate {
    /// The four-digit year.
    pub year: String,
    /// The two-digit month, when printed.
    pub month: Option<String>,
    /// The two-digit day, when printed.
    pub day: Option<String>,
}

impl JcgmDate {
    /// A year-only date.
    pub fn year(year: &str) -> Self {
        Self {
            year: year.to_string(),
            month: None,
            day: None,
        }
    }

    /// The gem's `cast(:date)`: a dashed string splits into
    /// year/month/day, anything else is the year alone.
    fn cast(text: &str) -> Self {
        let mut parts = text.split('-');
        let year = parts.next().unwrap_or_default().to_string();
        let month = parts.next().map(str::to_string);
        let day = parts.next().map(str::to_string);
        Self { year, month, day }
    }

    /// `Date#present?`: the year is set.
    fn present(&self) -> bool {
        !self.year.is_empty()
    }

    /// `Date#to_s`: `2022-11-28` / `2008` (the month and day pad to
    /// two digits).
    fn render(&self) -> String {
        if let Some(month) = &self.month {
            let mut result = format!("{}-{}", self.year, pad2(month));
            if let Some(day) = &self.day {
                result.push_str(&format!("-{}", pad2(day)));
            }
            result
        } else {
            self.year.clone()
        }
    }

    /// `Date#render(context: urn)`: the year alone — the generator's
    /// documented gap (a full date's month and day never reach the
    /// URN).
    fn urn(&self) -> Option<&str> {
        self.present().then_some(self.year.as_str())
    }
}

fn pad2(value: &str) -> String {
    format!("{value:0>2}")
}

/// A document language (`Components::Language`): the ISO 639 code plus
/// the printed spelling (`(E)` is `en`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JcgmLanguage {
    /// The ISO 639 code (`en`, `fr`).
    pub code: String,
    /// The printed spelling (`E`, `F`); nil when the record carried
    /// none (the attribute has no default in the reference).
    pub original_code: Option<String>,
}

impl JcgmLanguage {
    /// The gem's `cast(:languages)` per token: a single letter maps
    /// through the table, anything else is its own code; the input
    /// spelling is kept as `original_code`.
    fn cast(token: &str) -> Self {
        let code = if token.chars().count() == 1 {
            LANG_CHAR_MAP
                .iter()
                .find(|(letter, _)| *letter == token)
                .map(|(_, code)| (*code).to_string())
                .unwrap_or_else(|| token.to_string())
        } else {
            token.to_string()
        };
        Self {
            code,
            original_code: Some(token.to_string()),
        }
    }

    /// The canonical hash: the component's own `to_hash` (a nil
    /// `original_code` does not serialize).
    fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("code".into(), self.code.clone().into());
        if let Some(original_code) = &self.original_code {
            object.insert("original_code".into(), original_code.clone().into());
        }
        Value::Object(object)
    }

    fn from_hash(hash: &Value) -> Option<Self> {
        Some(Self {
            code: hash.get("code").and_then(Value::as_str)?.to_string(),
            original_code: hash
                .get("original_code")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }
}

/// A JCGM identifier — one of the five classes (`JcgmKind`); the
/// amendments and corrigenda hold their base document on `base`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JcgmIdentifier {
    /// The class.
    pub kind: JcgmKind,
    /// The document number (`100`, `GUM`, `VIM-3`, the GUM part `6`,
    /// the meeting ordinal `17`, or the supplement's own `1`).
    pub number: Option<String>,
    /// The publication date.
    pub date: Option<JcgmDate>,
    /// The document languages.
    pub languages: Vec<JcgmLanguage>,
    /// The amended / corrected guide.
    pub base: Option<Box<JcgmIdentifier>>,
}

/// A normalized bound map: the span-wrapped capture leaves scalarized,
/// the null-valued members dropped, a top-level capture array folded.
type Tree = Map<String, Value>;

impl JcgmIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = jcgm_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Jcgm::Builder#build`).
    pub fn build(bound: &Value) -> Result<Self> {
        Self::build_tree(&bound_tree(bound))
    }

    /// The builder over a normalized flat capture map.
    fn build_tree(tree: &Tree) -> Result<Self> {
        let text = |key: &str| tree.get(key).and_then(capture_str);

        // `Builder#unflatten_supplement`: a supplement token with no
        // nested base means the flat map still carries the base's
        // canonical captures — move them under `base` and let the
        // supplement layer take its own `supp_number` / `supp_date`.
        let stage = text("type_with_stage");
        let is_supplement = matches!(stage, Some("Amd" | "Cor" | "Corrigendum"));
        if is_supplement && !tree.contains_key("base") {
            let mut base = Tree::new();
            for key in ["publisher", "number", "gum_number", "date", "languages"] {
                if let Some(value) = tree.get(key) {
                    base.insert(key.to_string(), value.clone());
                }
            }
            let mut supplement = Tree::new();
            supplement.insert("type_with_stage".into(), stage.unwrap_or_default().into());
            if let Some(supp_number) = text("supp_number") {
                supplement.insert("number".into(), supp_number.into());
            }
            if let Some(supp_date) = text("supp_date") {
                supplement.insert("date".into(), supp_date.into());
            }
            supplement.insert("base".into(), Value::Object(base));
            return Self::build_tree(&supplement);
        }

        // `locate_identifier_klass`: a supplement by its token, then
        // the GUM guide by its bound part number, then the plain guide
        // (no token at all — never the ambiguous `locate_stage("")`),
        // else the token's class.
        let kind = if tree.contains_key("base") {
            JcgmKind::from_stage_token(stage.ok_or_else(|| Error::InvalidHash {
                detail: "a supplement bound map carries no type_with_stage".to_string(),
            })?)?
        } else if tree.contains_key("gum_number") {
            JcgmKind::GumGuide
        } else {
            match stage {
                None => JcgmKind::Guide,
                Some(token) => JcgmKind::from_stage_token(token)?,
            }
        };

        // The GUM part number folds back onto the shared `number`.
        let number = text("gum_number")
            .or_else(|| text("number"))
            .map(str::to_string);
        let date = text("date").map(JcgmDate::cast);
        let languages = text("languages")
            .map(|languages| {
                languages
                    .split('/')
                    .map(|token| JcgmLanguage::cast(token.trim()))
                    .collect()
            })
            .unwrap_or_default();
        let base = match tree.get("base") {
            Some(Value::Object(base)) => Some(Box::new(Self::build_tree(base)?)),
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "base is not a mapping".to_string(),
                })
            }
            None => None,
        };

        Ok(Self {
            kind,
            number,
            date,
            languages,
            base,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = JcgmKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not a jcgm class: {tag:?}"),
        })?;

        // The date reads back off the flat `year` / `month` / `day`
        // scalars (`year_from_kv` and siblings create the component
        // lazily).
        let year = optional_hash_str(hash, "year");
        let month = optional_hash_str(hash, "month");
        let day = optional_hash_str(hash, "day");
        let date = match (year, month, day) {
            (None, None, None) => None,
            (year, month, day) => Some(JcgmDate {
                year: year.unwrap_or_default().to_string(),
                month: month.map(str::to_string),
                day: day.map(str::to_string),
            }),
        };

        let languages = match hash.get("languages") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(JcgmLanguage::from_hash)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| Error::InvalidHash {
                    detail: "a language entry has no code".to_string(),
                })?,
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "languages is not an array".to_string(),
                })
            }
        };

        let base = match hash.get("base") {
            None | Some(Value::Null) => None,
            Some(base) => Some(Box::new(Self::from_hash(base)?)),
        };

        Ok(Self {
            kind,
            number: optional_hash_str(hash, "number").map(str::to_string),
            date,
            languages,
            base,
        })
    }

    /// The canonical hash (`SingleIdentifier`'s compact `key_value`):
    /// `_type` first, then the per-instance attributes — `number`, the
    /// date's flat `year` / `month` / `day`, the languages, and the
    /// supplement's nested `base`. The publisher and the derived type /
    /// stage / typed_stage never serialize.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(number) = &self.number {
            if !number.is_empty() {
                object.insert("number".into(), number.clone().into());
            }
        }
        if let Some(date) = &self.date {
            for (key, value) in [
                ("year", Some(&date.year)),
                ("month", date.month.as_ref()),
                ("day", date.day.as_ref()),
            ] {
                if let Some(value) = value {
                    if !value.is_empty() {
                        object.insert(key.into(), value.clone().into());
                    }
                }
            }
        }
        if !self.languages.is_empty() {
            object.insert(
                "languages".into(),
                Value::Array(self.languages.iter().map(JcgmLanguage::to_hash).collect()),
            );
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Jcgm::Renderer`).
    pub fn to_human(&self) -> String {
        match self.kind {
            JcgmKind::Meeting => {
                let mut result = format!("JCGM {} Meeting", self.ordinal());
                if let Some(date) = &self.date {
                    if date.present() {
                        result.push_str(&format!(" ({})", date.year));
                    }
                }
                result
            }
            JcgmKind::Amendment => {
                let mut result = self
                    .base
                    .as_deref()
                    .map(JcgmIdentifier::to_human)
                    .unwrap_or_default();
                result.push_str("/Amd");
                if let Some(number) = &self.number {
                    result.push_str(&format!(" {number}"));
                }
                if let Some(date) = &self.date {
                    if date.present() {
                        result.push_str(&format!(":{}", date.render()));
                    }
                }
                result
            }
            JcgmKind::Corrigendum => {
                // Two surface forms: the numbered `…/Cor 1:2009` and
                // the JCGM-native word form `… Corrigendum`.
                let base = self
                    .base
                    .as_deref()
                    .map(JcgmIdentifier::to_human)
                    .unwrap_or_default();
                match &self.number {
                    Some(number) => {
                        let mut result = format!("{base}/Cor {number}");
                        if let Some(date) = &self.date {
                            if date.present() {
                                result.push_str(&format!(":{}", date.render()));
                            }
                        }
                        result
                    }
                    None => format!("{base} Corrigendum"),
                }
            }
            JcgmKind::GumGuide => {
                let mut result = String::from(PUBLISHER);
                if let Some(number) = &self.number {
                    result.push_str(&format!(" GUM-{number}"));
                }
                if let Some(date) = &self.date {
                    if date.present() {
                        result.push_str(&format!(":{}", date.render()));
                    }
                }
                result.push_str(&self.language_portion(true));
                result
            }
            JcgmKind::Guide => {
                // `number_portion`: the number followed by the YEAR
                // alone (a guide's full date prints its year only).
                let mut portion = self.number.clone().unwrap_or_default();
                if let Some(date) = &self.date {
                    if date.present() {
                        portion.push_str(&format!(":{}", date.year));
                    }
                }
                let mut result = String::from(PUBLISHER);
                if !portion.is_empty() {
                    result.push_str(&format!(" {portion}"));
                }
                result.push_str(&self.language_portion(false));
                result
            }
        }
    }

    /// The `urn:jcgm:…` URN (`Pubid::Jcgm::UrnGenerator`): the meeting
    /// series, the supplement over its base's segments, the `gum.N`
    /// number form of the GUM guides, and the plain guide's number /
    /// year / language segments.
    pub fn to_urn(&self) -> String {
        match self.kind {
            JcgmKind::Meeting => {
                let mut parts = vec!["urn".to_string(), "jcgm".into(), "meeting".into()];
                if let Some(number) = &self.number {
                    parts.push(number.clone());
                }
                if let Some(year) = self.date.as_ref().and_then(JcgmDate::urn) {
                    parts.push(year.to_string());
                }
                parts.join(":")
            }
            JcgmKind::Amendment | JcgmKind::Corrigendum => {
                let Some(base) = &self.base else {
                    return "urn:jcgm:unknown".to_string();
                };
                let mut parts = base.base_urn_parts();
                parts.push(self.kind.urn_marker().unwrap_or_default().to_string());
                if let Some(number) = &self.number {
                    parts.push(number.clone());
                }
                if let Some(year) = self.date.as_ref().and_then(JcgmDate::urn) {
                    parts.push(year.to_string());
                }
                parts.join(":")
            }
            JcgmKind::GumGuide | JcgmKind::Guide => self.base_urn_parts().join(":"),
        }
    }

    /// `generate_base_urn`: `urn:jcgm:<number>[:<year>][:<languages>]`,
    /// where a GUM guide's number takes the `gum.N` form (the guide type
    /// codes are implied by the number form and never appended). The
    /// generator's part / subpart / edition / stage-iteration branches
    /// are unreachable (the grammar binds none of them and the hash maps
    /// none of them).
    fn base_urn_parts(&self) -> Vec<String> {
        let mut parts = vec!["urn".to_string(), "jcgm".to_string()];
        match (&self.kind, &self.number) {
            (JcgmKind::GumGuide, Some(number)) => parts.push(format!("gum.{number}")),
            (_, Some(number)) => parts.push(number.clone()),
            (_, None) => {}
        }
        if let Some(year) = self.date.as_ref().and_then(JcgmDate::urn) {
            parts.push(year.to_string());
        }
        if !self.languages.is_empty() {
            parts.push(self.language_codes());
        }
        parts
    }

    /// The language codes, comma-joined (`en,fr`).
    fn language_codes(&self) -> String {
        self.languages
            .iter()
            .map(|language| language.code.as_str())
            .collect::<Vec<_>>()
            .join(",")
    }

    /// The printed language portion: the ORIGINAL spellings, slash-joined
    /// (`(E/F)`). A language record that carries no spelling prints
    /// nothing under the plain guide's `language_portion` and falls back
    /// to its code under the GUM guide's (`original_code || code`).
    fn language_portion(&self, fallback_to_code: bool) -> String {
        if self.languages.is_empty() {
            return String::new();
        }
        let codes = self
            .languages
            .iter()
            .map(|language| {
                language
                    .original_code
                    .as_deref()
                    .unwrap_or(if fallback_to_code {
                        language.code.as_str()
                    } else {
                        ""
                    })
            })
            .collect::<Vec<_>>()
            .join("/");
        format!("({codes})")
    }

    /// `Identifiers::Meeting.ordinal`: the meeting ordinal with its
    /// naive last-digit suffix (`11st`, `12nd`, `13rd` — the real
    /// records print the teens without the English exception).
    fn ordinal(&self) -> String {
        let number = self.number.as_deref().unwrap_or_default();
        let n: i64 = number.trim().parse().unwrap_or(0);
        let suffix = match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        };
        format!("{n}{suffix}")
    }
}

/// The artifact's bound map → the builder tree (the span-wrapped capture
/// leaves scalarized, a top-level capture array folded, the null-valued
/// members dropped).
fn bound_tree(bound: &Value) -> Tree {
    let normalized = normalize_shape(bound);
    let folded = match normalized {
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key, value);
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

#[cfg(test)]
mod tests {
    use super::{JcgmDate, JcgmIdentifier, JcgmKind};
    use serde_json::json;

    fn parse(input: &str) -> JcgmIdentifier {
        JcgmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn a_guide_renders_its_number_and_year() {
        let bare = parse("JCGM 100");
        assert_eq!(bare.kind, JcgmKind::Guide);
        assert_eq!(bare.number.as_deref(), Some("100"));
        assert!(bare.date.is_none());
        assert_eq!(
            bare.to_hash(),
            json!({"_type": "pubid:jcgm:guide", "number": "100"})
        );
        assert_eq!(bare.to_human(), "JCGM 100");
        assert_eq!(bare.to_urn(), "urn:jcgm:100");

        let dated = parse("JCGM 100:2008");
        assert_eq!(dated.date.as_ref(), Some(&JcgmDate::year("2008")));
        assert_eq!(dated.to_hash()["year"], "2008");
        assert_eq!(dated.to_urn(), "urn:jcgm:100:2008");
    }

    #[test]
    fn the_languages_carry_their_printed_spelling() {
        let french = parse("JCGM 200:2008(F)");
        assert_eq!(french.languages.len(), 1);
        assert_eq!(french.languages[0].code, "fr");
        assert_eq!(french.languages[0].original_code.as_deref(), Some("F"));
        assert_eq!(
            french.to_hash()["languages"],
            json!([{"code": "fr", "original_code": "F"}])
        );
        assert_eq!(french.to_human(), "JCGM 200:2008(F)");
        assert_eq!(french.to_urn(), "urn:jcgm:200:2008:fr");

        let both = parse("JCGM 200:2012(E/F)");
        assert_eq!(both.to_human(), "JCGM 200:2012(E/F)");
        assert_eq!(both.to_urn(), "urn:jcgm:200:2012:en,fr");

        let reversed = parse("JCGM 200:2012(F/E)");
        assert_eq!(reversed.to_urn(), "urn:jcgm:200:2012:fr,en");
    }

    #[test]
    fn the_named_guides_are_plain_guides() {
        // `JCGM GUM` and `JCGM VIM-3` bind the named_number capture, not
        // the GUM-series part number: they are plain guides.
        let gum = parse("JCGM GUM");
        assert_eq!(gum.kind, JcgmKind::Guide);
        assert_eq!(gum.number.as_deref(), Some("GUM"));
        assert_eq!(gum.to_urn(), "urn:jcgm:GUM");
        let vim = parse("JCGM VIM-3");
        assert_eq!(vim.kind, JcgmKind::Guide);
        assert_eq!(vim.number.as_deref(), Some("VIM-3"));
        assert_eq!(vim.to_human(), "JCGM VIM-3");
        assert_eq!(vim.to_urn(), "urn:jcgm:VIM-3");
    }

    #[test]
    fn the_gum_series_folds_its_part_number_and_prints_the_full_date() {
        let gum = parse("JCGM GUM-6:2020");
        assert_eq!(gum.kind, JcgmKind::GumGuide);
        assert_eq!(gum.number.as_deref(), Some("6"));
        assert_eq!(
            gum.to_hash(),
            json!({
                "_type": "pubid:jcgm:gum-guide", "number": "6", "year": "2020"
            })
        );
        assert_eq!(gum.to_human(), "JCGM GUM-6:2020");
        assert_eq!(gum.to_urn(), "urn:jcgm:gum.6:2020");

        // The generator's documented gap: the URN carries a full date's
        // year alone.
        let dated = parse("JCGM GUM-1:2022-11-28");
        assert_eq!(dated.to_hash()["month"], "11");
        assert_eq!(dated.to_hash()["day"], "28");
        assert_eq!(dated.to_human(), "JCGM GUM-1:2022-11-28");
        assert_eq!(dated.to_urn(), "urn:jcgm:gum.1:2022");
    }

    #[test]
    fn the_meetings_print_the_naive_ordinal() {
        for (input, urn) in [
            ("JCGM 11st Meeting (2006)", "urn:jcgm:meeting:11:2006"),
            ("JCGM 12nd Meeting (2007)", "urn:jcgm:meeting:12:2007"),
            ("JCGM 13rd Meeting (2008)", "urn:jcgm:meeting:13:2008"),
            ("JCGM 17th Meeting (2012)", "urn:jcgm:meeting:17:2012"),
        ] {
            let meeting = parse(input);
            assert_eq!(meeting.kind, JcgmKind::Meeting, "{input}");
            assert_eq!(meeting.to_human(), input, "{input}");
            assert_eq!(meeting.to_urn(), urn, "{input}");
        }
        // The year is a separable component: the dateless meeting is a
        // valid identifier.
        let dateless = parse("JCGM 11st Meeting");
        assert!(dateless.date.is_none());
        assert_eq!(
            dateless.to_hash(),
            json!({"_type": "pubid:jcgm:meeting", "number": "11"})
        );
        assert_eq!(dateless.to_human(), "JCGM 11st Meeting");
        assert_eq!(dateless.to_urn(), "urn:jcgm:meeting:11");
    }

    #[test]
    fn the_amendments_rebuild_their_nested_base() {
        let amd = parse("JCGM 100:2008/Amd 1:2026");
        assert_eq!(amd.kind, JcgmKind::Amendment);
        assert_eq!(amd.number.as_deref(), Some("1"));
        assert_eq!(amd.date.as_ref(), Some(&JcgmDate::year("2026")));
        let base = amd.base.as_deref().expect("base");
        assert_eq!(base.kind, JcgmKind::Guide);
        assert_eq!(base.number.as_deref(), Some("100"));
        assert_eq!(
            amd.to_hash(),
            json!({
                "_type": "pubid:jcgm:amendment",
                "number": "1",
                "year": "2026",
                "base": {"_type": "pubid:jcgm:guide", "number": "100", "year": "2008"},
            })
        );
        assert_eq!(amd.to_human(), "JCGM 100:2008/Amd 1:2026");
        assert_eq!(amd.to_urn(), "urn:jcgm:100:2008:amendment:1:2026");

        // The dotted supplement spellings are input-only: the render
        // normalizes to the new style (`Amd 1`).
        let dotted = parse("JCGM 100:2008/Amd.1:2026");
        assert_eq!(dotted, amd);

        let undated = parse("JCGM 100:2008/Amd 1");
        assert!(undated.date.is_none());
        assert_eq!(undated.to_human(), "JCGM 100:2008/Amd 1");
        assert_eq!(undated.to_urn(), "urn:jcgm:100:2008:amendment:1");

        let full_date = parse("JCGM 100:2008/Amd 1:2025-07-25");
        assert_eq!(full_date.to_human(), "JCGM 100:2008/Amd 1:2025-07-25");
        assert_eq!(full_date.to_urn(), "urn:jcgm:100:2008:amendment:1:2025");
    }

    #[test]
    fn the_corrigenda_have_two_surface_forms() {
        let numbered = parse("JCGM 101:2008/Cor 1:2009");
        assert_eq!(numbered.kind, JcgmKind::Corrigendum);
        assert_eq!(numbered.number.as_deref(), Some("1"));
        assert_eq!(numbered.to_human(), "JCGM 101:2008/Cor 1:2009");
        assert_eq!(numbered.to_urn(), "urn:jcgm:101:2008:corrigendum:1:2009");
        let dotted = parse("JCGM 101:2008/Cor.1:2009");
        assert_eq!(dotted, numbered);
        let spaced = parse("JCGM 101:2008/Cor. 1:2009");
        assert_eq!(spaced, numbered);

        // The JCGM-native word form carries no number.
        let word = parse("JCGM 200:2008 Corrigendum");
        assert!(word.number.is_none());
        assert!(word.to_hash().get("number").is_none());
        assert_eq!(word.to_human(), "JCGM 200:2008 Corrigendum");
        assert_eq!(word.to_urn(), "urn:jcgm:200:2008:corrigendum");
    }

    #[test]
    fn a_gum_guide_base_keeps_its_gum_number_form_in_the_urn() {
        let amd = parse("JCGM GUM-6:2020/Amd 1:2026");
        assert_eq!(
            amd.base.as_deref().map(|base| base.kind),
            Some(JcgmKind::GumGuide)
        );
        assert_eq!(amd.to_human(), "JCGM GUM-6:2020/Amd 1:2026");
        assert_eq!(amd.to_urn(), "urn:jcgm:gum.6:2020:amendment:1:2026");
    }

    #[test]
    fn a_base_language_reaches_the_supplement_urn_through_the_base() {
        let amd = parse("JCGM 200:2008(F)/Amd 1:2026");
        assert_eq!(amd.to_human(), "JCGM 200:2008(F)/Amd 1:2026");
        assert_eq!(amd.to_urn(), "urn:jcgm:200:2008:fr:amendment:1:2026");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "JCGM 100",
            "JCGM 100:2008",
            "JCGM 200:2012(E/F)",
            "JCGM GUM",
            "JCGM VIM-3",
            "JCGM GUM-1:2022-11-28",
            "JCGM 11st Meeting",
            "JCGM 17th Meeting (2012)",
            "JCGM 100:2008/Amd 1:2026",
            "JCGM 100:2008/Amd 1",
            "JCGM 101:2008/Cor 1:2009",
            "JCGM 200:2008 Corrigendum",
        ] {
            let id = parse(input);
            let rebuilt = JcgmIdentifier::from_hash(&id.to_hash()).expect(input);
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
            "JCGM",
            "JCGM 100:",
            "JCGM 11st Meeting ()",
            "JCGM 100:2008/Amd",
            "JCGM 100:2008/Cor 1:",
            "ISO 9001:2015",
        ] {
            assert!(
                JcgmIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
