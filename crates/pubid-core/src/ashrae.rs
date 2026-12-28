//! The `ashrae` flavor: ASHRAE standards and guidelines, and the five
//! supplement classes that attach to them (pubid#50, the benchmark-parity
//! round).
//!
//! Two single-document leaves — `Standard` and `Guideline`
//! (`pubid:ashrae:standard` / `pubid:ashrae:guideline`) — carry the
//! document `number` (the relaton index key, `90.1`, `90A,B,C`, `0.3P`)
//! and the edition `year`; five supplement leaves wrap a base document:
//! `Addendum` (`ASHRAE Addendum a to Standard 15-2001`), `CombinedAddenda`
//! (`ASHRAE Addenda c and d to Standard 15-1994`), `Errata`
//! (`ASHRAE Guideline 0-2005 Errata (September 28, 2011)`), `Interpretation`
//! (`Interpretations for Standard 15.2-2022`) and `AddendaPackage`
//! (`ASHRAE Standard 52.2-1999: Addenda Supplement Package`).
//!
//! The artifact binds one entry over a wrapper-key dispatch: the plain
//! leaves read the flat captures (or the `base` subtree they are nested
//! under), while every supplement reads its own wrapper hash
//! (`publisher_addendum`, `combined_addenda`, `addenda_package`, …) — the
//! same dispatch `Pubid::Ashrae::Builder#build` runs, in the same order.
//! The gem's pre-parse ingestion normalization (`Parser.normalize_input`:
//! whitespace collapsing, `RA` spacing, `", and"` folding, paren
//! balancing) is Tier-3 preprocessing the artifact does not carry, so
//! [`normalize_input`] mirrors it here.
//!
//! The hash is the reference's attribute table with the facet DEFAULTS
//! dropped: the publisher (`ASHRAE`) and the type (`Standard` /
//! `Guideline`, whose value the `_type` tag already names) never
//! serialize. A supplement carries no number of its own — it reaches the
//! index key through its `base`.
//!
//! The URN of a document is `urn:ashrae:<number>[:<year>]:<type>` plus the
//! identity atoms in their canonical order
//! (`[:<suffix>][:reaff.<year>][:copub.<copublisher>]`); a supplement's URN
//! is its base's URN plus one marker segment (`add.a`, `adds.a-b`,
//! `errata.2008-10-10`, `interp`, `pkg.supplement-package`).

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::artifact::ashrae_artifact;
use crate::bound::{capture_str, hash_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every ashrae tag carries.
pub const KIND_PREFIX: &str = "pubid:ashrae:";

/// The URN namespace the flavor emits under.
pub const URN_NAMESPACE: &str = "urn:ashrae:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The default publisher — a value equal to it never serializes.
const DEFAULT_PUBLISHER: &str = "ASHRAE";

/// The month names, in the order the grammar matches them (`Builder::MONTH_NAMES`).
const MONTH_NAMES: [&str; 12] = [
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

/// The seven ASHRAE identifier classes (`Pubid::Ashrae::Identifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AshraeKind {
    /// An ASHRAE Standard (`ASHRAE Standard 15-2024`).
    Standard,
    /// An ASHRAE Guideline (`ASHRAE Guideline 0-2019`).
    Guideline,
    /// An addendum to a standard or guideline.
    Addendum,
    /// Several addenda named together.
    CombinedAddenda,
    /// The errata sheet of a document, identified by its date.
    Errata,
    /// The interpretations of a document.
    Interpretation,
    /// A package of addenda.
    AddendaPackage,
}

impl AshraeKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            AshraeKind::Standard => "pubid:ashrae:standard",
            AshraeKind::Guideline => "pubid:ashrae:guideline",
            AshraeKind::Addendum => "pubid:ashrae:addendum",
            AshraeKind::CombinedAddenda => "pubid:ashrae:combined-addenda",
            AshraeKind::Errata => "pubid:ashrae:errata",
            AshraeKind::Interpretation => "pubid:ashrae:interpretation",
            AshraeKind::AddendaPackage => "pubid:ashrae:addenda-package",
        }
    }

    /// The tag's class.
    fn from_type_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:ashrae:standard" => AshraeKind::Standard,
            "pubid:ashrae:guideline" => AshraeKind::Guideline,
            "pubid:ashrae:addendum" => AshraeKind::Addendum,
            "pubid:ashrae:combined-addenda" => AshraeKind::CombinedAddenda,
            "pubid:ashrae:errata" => AshraeKind::Errata,
            "pubid:ashrae:interpretation" => AshraeKind::Interpretation,
            "pubid:ashrae:addenda-package" => AshraeKind::AddendaPackage,
            _ => return None,
        })
    }

    /// The `type` attribute the class defaults to (the token the URN's
    /// type slot and the printed designation carry); a supplement reads it
    /// off its `base`.
    fn default_type(self) -> &'static str {
        match self {
            AshraeKind::Guideline => "Guideline",
            _ => "Standard",
        }
    }

    /// Whether the class is one of the five `SupplementIdentifier` leaves.
    fn is_supplement(self) -> bool {
        matches!(
            self,
            AshraeKind::Addendum
                | AshraeKind::CombinedAddenda
                | AshraeKind::Errata
                | AshraeKind::Interpretation
                | AshraeKind::AddendaPackage
        )
    }

    /// Whether the class delegates `copublisher` to its base
    /// (`Addendum#copublisher` and its two siblings).
    fn delegates_copublisher(self) -> bool {
        matches!(
            self,
            AshraeKind::Addendum | AshraeKind::CombinedAddenda | AshraeKind::AddendaPackage
        )
    }

    /// The class the builder picks for a `type` capture
    /// (`Builder#determine_identifier_class`: a Guideline, else a Standard).
    fn from_type_capture(value: Option<&str>) -> Self {
        match value {
            Some("Guideline") => AshraeKind::Guideline,
            _ => AshraeKind::Standard,
        }
    }
}

/// An errata sheet's date, the document's identity
/// (`ASHRAE Guideline 14-2002 Errata (October 10, 2008)`). The month and
/// the day are stored padded to two digits, so two identifiers cannot
/// differ by a leading zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AshraeDate {
    /// The erratum year — absent on the month-and-day-only face.
    pub year: Option<String>,
    /// The month, two digits (`10`).
    pub month: Option<String>,
    /// The day, two digits (`10`).
    pub day: Option<String>,
}

impl AshraeDate {
    /// The sortable form the URN marker and the MR slug carry
    /// (`2008-10-10`, or `08-21` when the face states no year).
    fn slug(&self) -> Option<String> {
        let parts: Vec<&str> = [&self.year, &self.month, &self.day]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        (!parts.is_empty()).then(|| parts.join("-"))
    }

    fn to_hash(&self) -> Value {
        let mut object = Map::new();
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(month) = &self.month {
            object.insert("month".into(), month.clone().into());
        }
        if let Some(day) = &self.day {
            object.insert("day".into(), day.clone().into());
        }
        Value::Object(object)
    }
}

/// An ASHRAE identifier: one of the seven classes over the shared
/// attribute table (an attribute the class does not use stays `None` and
/// never serializes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AshraeIdentifier {
    /// The concrete class (drives `_type`, the render shape and the URN).
    pub kind: AshraeKind,
    /// The document number — the relaton index key, on the two
    /// single-document leaves only.
    pub number: Option<String>,
    /// The edition year of the base document.
    pub year: Option<String>,
    /// The trailing project marker (`R` revision, `P` proposed).
    pub suffix: Option<String>,
    /// The reaffirmation year (`RA 2017`).
    pub reaffirmed: Option<String>,
    /// The copublisher of a joint face (`ANSI/ASHRAE`, `ANSI/ASHRAE/IES`).
    pub copublisher: Option<String>,
    /// The addendum letter (`a`, `ab`, `62o`).
    pub addendum_code: Option<String>,
    /// The letter list of a combined-addenda record (`c, d`).
    pub addendum_codes: Option<String>,
    /// The package description (`Supplement`, `Supplement Package`).
    pub package_description: Option<String>,
    /// The erratum date.
    pub date: Option<AshraeDate>,
    /// The document a supplement attaches to.
    pub base: Option<Box<AshraeIdentifier>>,
}

impl AshraeIdentifier {
    /// The pre-parse ingestion normalization the reference runs before the
    /// grammar (`Pubid::Ashrae::Parser.normalize_input`): whitespace
    /// collapsing, `RA` spacing, trailing punctuation, paren balancing and
    /// the `", and"` folding that keeps the addenda code lists parseable.
    pub fn normalize_input(input: &str) -> String {
        let mut cleaned = input.trim().to_string();
        // The fixture format `!original!canonical`: parse the original.
        if cleaned.starts_with('!') {
            let parts: Vec<&str> = cleaned.split('!').collect();
            if parts.len() >= 3 {
                cleaned = parts[1].to_string();
            }
        }
        cleaned = collapse_whitespace(&cleaned);
        cleaned = Regex::new(r"\(RA\s+(\d{4})\)")
            .expect("a valid pattern")
            .replace_all(&cleaned, "(RA $1)")
            .to_string();
        cleaned = Regex::new(r"RA\s+(\d{4})")
            .expect("a valid pattern")
            .replace_all(&cleaned, "RA $1")
            .to_string();
        if cleaned.ends_with(',') || cleaned.ends_with('.') {
            cleaned.pop();
        }
        cleaned = cleaned.replace("))", ")");
        let open = cleaned.matches('(').count();
        let close = cleaned.matches(')').count();
        if open > close {
            cleaned.push_str(&")".repeat(open - close));
        }
        cleaned = Regex::new(r"-\s+")
            .expect("a valid pattern")
            .replace_all(&cleaned, "-")
            .to_string();
        cleaned = collapse_whitespace(&cleaned);

        if Regex::new(r"\bAddenda\s+")
            .expect("a valid pattern")
            .is_match(&cleaned)
            || Regex::new(r"\bAddendum\s+")
                .expect("a valid pattern")
                .is_match(&cleaned)
        {
            // The code list ends at the first `to` / `for` / `(` boundary;
            // only the portion before it holds the `, and` separators.
            let boundary = Regex::new(r"\s+(?:to|for|\()").expect("a valid pattern");
            cleaned = match boundary.find(&cleaned) {
                Some(found) => {
                    let (before, after) = cleaned.split_at(found.start());
                    format!("{}{}", fold_and_separators(before), after)
                }
                None => fold_and_separators(&cleaned),
            };
            // "Addendum a, b" names several addenda: the plural word.
            cleaned = Regex::new(r"(?i)\bAddendum\s+([a-z]+)\s*,\s*")
                .expect("a valid pattern")
                .replace_all(&cleaned, "Addenda $1, ")
                .to_string();
        }
        cleaned
    }

    /// Parse an input spelling (`Pubid::Ashrae::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = ashrae_artifact()?;
        let normalized = Self::normalize_input(input);
        let bound = artifact.parse_and_bind(ENTRY, &normalized)?;
        Self::build(&bound)
    }

    /// The builder cast over the bound hash
    /// (`Pubid::Ashrae::Builder#build`): the wrapper-key dispatch in the
    /// reference's order, else the plain-identifier path.
    pub fn build(bound: &Value) -> Result<Self> {
        let tree = bound_tree(bound);
        // The errata face: the keyword capture rides the top level beside
        // the `base` subtree and the `errata_date` hash.
        if tree.contains_key("errata_keyword") {
            return Self::errata(&tree);
        }
        for wrapper in [
            "interpretation_identifier",
            "combined_addenda",
            "addenda_package",
            "addendum_identifier",
            "publisher_addendum",
            "publisher_addendum_copublisher",
            "publisher_addendum_copublisher_no_type",
            "addendum_no_type",
            "standard_addendum",
            "addendum",
            "publisher_base_addendum",
        ] {
            let Some(parsed) = tree.get(wrapper) else {
                continue;
            };
            return match wrapper {
                "interpretation_identifier" => Self::interpretation(parsed),
                "combined_addenda" => Self::combined_addenda(parsed),
                "addenda_package" => Self::addenda_package(parsed),
                // The six addendum wrappers share one builder
                // (`build_addendum_from_identifier` and its four siblings
                // all read the same flat captures off the wrapper).
                _ => Self::addendum(parsed),
            };
        }
        // The plain leaves: the base subtree when the grammar nested one.
        let parsed = match tree.get("base").and_then(Value::as_object) {
            Some(base) => base,
            None => &tree,
        };
        Self::single(parsed)
    }

    /// `Builder#extract_attributes` + `determine_identifier_class`: the two
    /// single-document leaves.
    fn single(parsed: &Map<String, Value>) -> Result<Self> {
        let kind = AshraeKind::from_type_capture(text(parsed, "type").as_deref());
        let (number, year) = code_and_year(parsed);
        Ok(Self {
            kind,
            number,
            year: year.or_else(|| text(parsed, "year")),
            suffix: text(parsed, "suffix"),
            reaffirmed: text(parsed, "reaffirmed"),
            copublisher: text(parsed, "copublisher"),
            addendum_code: None,
            addendum_codes: None,
            package_description: None,
            date: None,
            base: None,
        })
    }

    /// `Builder#build_errata`: the base plus the erratum date.
    fn errata(tree: &Map<String, Value>) -> Result<Self> {
        let base = Self::base_of(tree)?;
        Ok(Self {
            kind: AshraeKind::Errata,
            number: None,
            year: None,
            suffix: None,
            reaffirmed: None,
            copublisher: None,
            addendum_code: None,
            addendum_codes: None,
            package_description: None,
            date: tree.get("errata_date").and_then(errata_date),
            base: Some(Box::new(base)),
        })
    }

    /// `Builder#build_interpretation`.
    fn interpretation(parsed: &Value) -> Result<Self> {
        let base = Self::base_of(object_of(parsed)?)?;
        Ok(Self::supplement(AshraeKind::Interpretation, base))
    }

    /// `Builder#build_addendum_from_identifier` and its four siblings.
    fn addendum(parsed: &Value) -> Result<Self> {
        let parsed = object_of(parsed)?;
        let base = Self::base_of(parsed)?;
        let mut id = Self::supplement(AshraeKind::Addendum, base);
        id.addendum_code = text(parsed, "addendum_code");
        Ok(id)
    }

    /// `Builder#build_combined_addenda`: the base plus the letter list
    /// (the first code, then the `additional_codes` run, comma-joined).
    fn combined_addenda(parsed: &Value) -> Result<Self> {
        let parsed = object_of(parsed)?;
        let mut id = Self::supplement(AshraeKind::CombinedAddenda, Self::base_of(parsed)?);
        let first = text(parsed, "addendum_code");
        let mut codes: Vec<String> = Vec::new();
        // The `additional_codes` capture is an array of `{addendum_code}`
        // hashes on the comma lists, and a single hash on the
        // `… through …` range form (`Builder#build_combined_addenda`
        // wraps the hash the same way).
        let additional = parsed.get("additional_codes").map(|value| match value {
            Value::Array(_) => value.clone(),
            other => Value::Array(vec![other.clone()]),
        });
        if let Some(Value::Array(items)) = additional {
            for item in &items {
                let code = match item {
                    // The grammar's array-of-hashes shape
                    // (`[{addendum_code: "f"}, …]`).
                    Value::Object(_) => text(item.as_object().expect("an object"), "addendum_code"),
                    other => capture_str(other).map(str::to_string),
                };
                // The separator word a loose list captured is not a code.
                if let Some(code) = code.filter(|code| code != "and") {
                    codes.push(code);
                }
            }
        }
        let addendum_codes = match (first, codes.is_empty()) {
            (None, true) => None,
            (first, _) => {
                let mut joined = first.unwrap_or_default();
                if !codes.is_empty() {
                    if !joined.is_empty() {
                        joined.push_str(", ");
                    }
                    joined.push_str(&codes.join(", "));
                }
                Some(joined)
            }
        };
        id.addendum_codes = addendum_codes;
        Ok(id)
    }

    /// `Builder#build_addenda_package`.
    fn addenda_package(parsed: &Value) -> Result<Self> {
        let parsed = object_of(parsed)?;
        let mut id = Self::supplement(AshraeKind::AddendaPackage, Self::base_of(parsed)?);
        id.package_description = text(parsed, "package_description");
        Ok(id)
    }

    /// A supplement shell over a built base: no attributes of its own.
    fn supplement(kind: AshraeKind, base: AshraeIdentifier) -> Self {
        Self {
            kind,
            number: None,
            year: None,
            suffix: None,
            reaffirmed: None,
            copublisher: None,
            addendum_code: None,
            addendum_codes: None,
            package_description: None,
            date: None,
            base: Some(Box::new(base)),
        }
    }

    /// `Builder#extract_base_attributes`: unwrap the `base` subtree when
    /// the parse nested one, then read the base document's captures.
    fn base_of(parsed: &Map<String, Value>) -> Result<AshraeIdentifier> {
        let nested = parsed.get("base").and_then(Value::as_object);
        let source = nested.unwrap_or(parsed);
        let kind = AshraeKind::from_type_capture(text(source, "type").as_deref());
        let (number, year) = code_and_year(source);
        Ok(AshraeIdentifier {
            kind,
            number,
            year: year.or_else(|| {
                text(source, "year").or_else(|| nested.and_then(|_| text(parsed, "year")))
            }),
            suffix: text(source, "suffix"),
            reaffirmed: text(source, "reaffirmed"),
            copublisher: text(source, "copublisher"),
            addendum_code: None,
            addendum_codes: None,
            package_description: None,
            date: None,
            base: None,
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(AshraeKind::from_type_tag)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown ashrae _type {:?}", hash.get("_type")),
            })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        if !kind.is_supplement() {
            return Ok(Self {
                kind,
                number: Some(hash_str(hash, "number")?.to_string()),
                year: read("year"),
                suffix: read("suffix"),
                reaffirmed: read("reaffirmed"),
                copublisher: read("copublisher"),
                addendum_code: None,
                addendum_codes: None,
                package_description: None,
                date: None,
                base: None,
            });
        }
        let base = Box::new(Self::from_hash(
            hash.get("base")
                .ok_or(Error::MissingAttribute { capture: "base" })?,
        )?);
        let mut id = Self::supplement(kind, *base);
        match kind {
            AshraeKind::Addendum => id.addendum_code = read("addendum_code"),
            AshraeKind::CombinedAddenda => id.addendum_codes = read("addendum_codes"),
            AshraeKind::AddendaPackage => id.package_description = read("package_description"),
            AshraeKind::Errata => id.date = hash.get("date").and_then(date_from_hash),
            _ => {}
        }
        Ok(id)
    }

    /// The effective copublisher: a delegating supplement reads its base's
    /// (`Addendum#copublisher`), every other class its own attribute.
    fn copublisher(&self) -> Option<&str> {
        match (self.kind.delegates_copublisher(), &self.base) {
            (true, Some(base)) => base.copublisher.as_deref(),
            _ => self.copublisher.as_deref(),
        }
    }

    /// The `type` token the designation and the URN carry.
    fn type_token(&self) -> &str {
        match self.kind {
            AshraeKind::Standard | AshraeKind::Guideline => self.kind.default_type(),
            _ => self
                .base
                .as_deref()
                .map(AshraeIdentifier::type_token)
                .unwrap_or("Standard"),
        }
    }

    /// The canonical hash: `_type` first, then the class's attributes
    /// (absent optionals are omitted; the facet defaults never serialize).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(copublisher) = self.copublisher() {
            object.insert("copublisher".into(), copublisher.to_string().into());
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if let Some(suffix) = &self.suffix {
            object.insert("suffix".into(), suffix.clone().into());
        }
        if let Some(reaffirmed) = &self.reaffirmed {
            object.insert("reaffirmed".into(), reaffirmed.clone().into());
        }
        if let Some(date) = &self.date {
            object.insert("date".into(), date.to_hash());
        }
        if let Some(code) = &self.addendum_code {
            object.insert("addendum_code".into(), code.clone().into());
        }
        if let Some(codes) = &self.addendum_codes {
            object.insert("addendum_codes".into(), codes.clone().into());
        }
        if let Some(description) = &self.package_description {
            object.insert("package_description".into(), description.clone().into());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Ashrae::Renderer`).
    pub fn to_human(&self) -> String {
        let base = self.base.as_deref();
        match self.kind {
            AshraeKind::Standard | AshraeKind::Guideline => self.render_single(),
            AshraeKind::Addendum => {
                let Some(base) = base else {
                    return self.render_single();
                };
                let result = match self.copublisher() {
                    Some(copublisher) => {
                        format!(
                            "{copublisher} Addendum {} to {}",
                            self.addendum_code(),
                            base.to_human()
                        )
                    }
                    None => {
                        let mut result = format!(
                            "ASHRAE Addendum {} to {} {}",
                            self.addendum_code(),
                            base.kind.default_type(),
                            base.number.as_deref().unwrap_or_default()
                        );
                        if let Some(year) = &base.year {
                            result.push('-');
                            result.push_str(year);
                        }
                        result
                    }
                };
                result
            }
            AshraeKind::AddendaPackage => {
                let Some(base) = base else {
                    return self.render_single();
                };
                let mut result = format!(
                    "ASHRAE {} {}",
                    base.kind.default_type(),
                    base.number.as_deref().unwrap_or_default()
                );
                if let Some(year) = &base.year {
                    result.push('-');
                    result.push_str(year);
                }
                if let Some(description) = &self.package_description {
                    result.push_str(": Addenda ");
                    result.push_str(description);
                }
                result
            }
            AshraeKind::CombinedAddenda => {
                let Some(base) = base else {
                    return self.render_single();
                };
                let mut result = match &self.addendum_codes {
                    Some(codes) => format!(
                        "ASHRAE Addenda {codes} to {} {}",
                        base.kind.default_type(),
                        base.number.as_deref().unwrap_or_default()
                    ),
                    None => format!(
                        "ASHRAE Addenda to {} {}",
                        base.kind.default_type(),
                        base.number.as_deref().unwrap_or_default()
                    ),
                };
                if let Some(year) = &base.year {
                    result.push('-');
                    result.push_str(year);
                }
                result
            }
            AshraeKind::Errata => {
                let Some(base) = base else {
                    return self.render_single();
                };
                let mut result = base.to_human();
                result.push_str(" Errata");
                if let Some(date) = self.date.as_ref().and_then(long_date) {
                    result.push_str(" (");
                    result.push_str(&date);
                    result.push(')');
                }
                result
            }
            AshraeKind::Interpretation => {
                let Some(base) = base else {
                    return self.render_single();
                };
                let mut result = format!(
                    "Interpretations for {} {}",
                    base.kind.default_type(),
                    base.number.as_deref().unwrap_or_default()
                );
                if let Some(year) = &base.year {
                    result.push('-');
                    result.push_str(year);
                }
                result
            }
        }
    }

    /// `Renderer#render_single`: `ASHRAE Standard 15-2024`, with the
    /// trailing markers the input spelled.
    fn render_single(&self) -> String {
        let mut result = format!("{} {}", DEFAULT_PUBLISHER, self.kind.default_type());
        result.push(' ');
        result.push_str(self.number.as_deref().unwrap_or_default());
        if let Some(year) = &self.year {
            result.push('-');
            result.push_str(year);
        }
        if let Some(suffix) = &self.suffix {
            result.push_str(suffix);
        }
        if let Some(reaffirmed) = &self.reaffirmed {
            result.push_str(" (RA");
            result.push_str(reaffirmed);
            result.push(')');
        }
        result
    }

    /// The addendum letter as printed (empty when the parse bound none).
    fn addendum_code(&self) -> &str {
        self.addendum_code.as_deref().unwrap_or_default()
    }

    /// The URN (`Pubid::Ashrae::UrnGenerator`): a document's own atoms, or
    /// its base's URN plus the supplement marker.
    pub fn to_urn(&self) -> String {
        if self.kind.is_supplement() {
            if let Some(base) = &self.base {
                let marker = self.supplement_marker();
                let base_urn = base.to_urn();
                return if marker.is_empty() {
                    base_urn
                } else {
                    format!("{base_urn}:{marker}")
                };
            }
        }
        self.document_urn()
    }

    /// The marker segment the MR slug and the URN share
    /// (`mr_supplement_suffix`), already filtered to `[a-z0-9.-]`.
    fn supplement_marker(&self) -> String {
        match self.kind {
            AshraeKind::Addendum => ["add", self.addendum_code().to_lowercase().as_str()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("."),
            AshraeKind::CombinedAddenda => [
                "adds",
                mr_sanitize(self.addendum_codes.as_deref())
                    .as_deref()
                    .unwrap_or_default(),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("."),
            AshraeKind::AddendaPackage => [
                "pkg",
                mr_sanitize(self.package_description.as_deref())
                    .as_deref()
                    .unwrap_or_default(),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("."),
            AshraeKind::Errata => [
                "errata",
                self.date
                    .as_ref()
                    .and_then(AshraeDate::slug)
                    .as_deref()
                    .unwrap_or_default(),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("."),
            AshraeKind::Interpretation => "interp".to_string(),
            AshraeKind::Standard | AshraeKind::Guideline => String::new(),
        }
    }

    /// `UrnGenerator#document_urn`.
    fn document_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "ashrae".to_string()];
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if let Some(year) = &self.year {
            parts.push(year.clone());
        }
        parts.push(self.type_token().to_lowercase());
        if let Some(suffix) = &self.suffix {
            parts.push(suffix.to_lowercase());
        }
        if let Some(reaffirmed) = &self.reaffirmed {
            parts.push(format!("reaff.{reaffirmed}"));
        }
        if let Some(copublisher) = self.copublisher() {
            parts.push(format!("copub.{}", copublisher.to_lowercase()));
        }
        parts.join(":")
    }

    /// Invert a document URN (`Pubid::Ashrae::UrnParser`): the number and
    /// the year rebuild the printed designation, which re-parses through
    /// the same artifact.
    pub fn parse_urn(urn: &str) -> Result<Self> {
        if !urn.to_lowercase().starts_with(URN_NAMESPACE) {
            return Err(Error::InvalidHash {
                detail: format!("invalid ASHRAE URN: {urn:?}"),
            });
        }
        let body = &urn[URN_NAMESPACE.len()..];
        let mut parts = body.split(':');
        let number = parts.next().unwrap_or_default();
        let year = parts.next();
        let mut text = format!("ASHRAE Standard {number}");
        if let Some(year) = year {
            text.push('-');
            text.push_str(year);
        }
        Self::parse(&text)
    }
}

/// The long date form ASHRAE prints on an errata sheet
/// (`Renderer#long_date`): the day loses its leading zero, and a date
/// that states no month prints its year alone.
fn long_date(date: &AshraeDate) -> Option<String> {
    let Some(month) = &date.month else {
        return date.year.clone();
    };
    let index = month.parse::<usize>().ok()?;
    let name = MONTH_NAMES.get(index.checked_sub(1)?)?;
    let Some(day) = &date.day else {
        return Some(
            format!("{} {}", name, date.year.as_deref().unwrap_or_default())
                .trim()
                .to_string(),
        );
    };
    let printed_day = day.parse::<u32>().unwrap_or(0);
    Some(match &date.year {
        Some(year) => format!("{name} {printed_day}, {year}"),
        None => format!("{name} {printed_day}"),
    })
}

/// `Identifier#mr_sanitize`, which the supplement markers share: filter by
/// the `[a-z0-9.-]` charset, so a comma in a code list or a slash in a
/// copublisher cannot reach a slug or a URN segment.
fn mr_sanitize(value: Option<&str>) -> Option<String> {
    let value = value?;
    if value.is_empty() {
        return None;
    }
    static RUN: OnceLock<Regex> = OnceLock::new();
    let run = RUN.get_or_init(|| Regex::new(r"[^a-z0-9.-]+").expect("a valid pattern"));
    static EDGE: OnceLock<Regex> = OnceLock::new();
    let edge = EDGE.get_or_init(|| Regex::new(r"^-+|-+$").expect("a valid pattern"));
    let lower = value.to_lowercase();
    let replaced = run.replace_all(&lower, "-");
    let sanitized = edge.replace_all(&replaced, "").to_string();
    (!sanitized.is_empty()).then_some(sanitized)
}

/// The bound hash → the builder tree (the span-wrapped capture leaves
/// scalarized, the null-valued members dropped).
fn bound_tree(bound: &Value) -> Map<String, Value> {
    drop_nulls(&normalize_shape(bound))
        .as_object()
        .cloned()
        .unwrap_or_default()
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
            let mut out = Map::new();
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

/// A wrapper capture's object body.
fn object_of(value: &Value) -> Result<&Map<String, Value>> {
    value.as_object().ok_or_else(|| Error::InvalidHash {
        detail: "a supplement wrapper is not a mapping".to_string(),
    })
}

/// `Builder#extract_value`: a captured scalar, trimmed; an empty or absent
/// capture reads as `None`.
fn text(tree: &Map<String, Value>, key: &str) -> Option<String> {
    capture_str(tree.get(key)?).map_and_trim()
}

/// The `code_with_year` wrapper carries the number and the edition year
/// together (`ANSI/ASHRAE/IES 100-2024`); the plain captures carry them
/// apart.
fn code_and_year(tree: &Map<String, Value>) -> (Option<String>, Option<String>) {
    if let Some(code_with_year) = tree.get("code_with_year").and_then(Value::as_object) {
        return (text(code_with_year, "code"), text(code_with_year, "year"));
    }
    (text(tree, "code"), None)
}

/// The errata date capture → the date component (`Builder#extract_errata_date`).
fn errata_date(value: &Value) -> Option<AshraeDate> {
    let parsed = value.as_object()?;
    if let Some(numeric) = text(parsed, "numeric_date") {
        let compact = numeric.replace(' ', "");
        let mut parts = compact.split('-');
        let month = parts.next()?;
        let day = parts.next()?;
        let year = parts.next();
        return Some(pad_date(year, month, day));
    }
    let month = text(parsed, "month").and_then(|name| {
        MONTH_NAMES
            .iter()
            .position(|candidate| *candidate == name)
            .map(|index| index + 1)
    });
    let day = text(parsed, "day");
    (month.is_some() && day.is_some()).then(|| {
        pad_date(
            text(parsed, "errata_year").as_deref(),
            &month.expect("a month").to_string(),
            day.as_deref().expect("a day"),
        )
    })
}

/// A date's hash → the component (the `from_hash` side).
fn date_from_hash(value: &Value) -> Option<AshraeDate> {
    let object = value.as_object()?;
    let read = |field: &str| {
        object
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let date = AshraeDate {
        year: read("year"),
        month: read("month"),
        day: read("day"),
    };
    (date.year.is_some() || date.month.is_some() || date.day.is_some()).then_some(date)
}

/// `Builder#pad2`: a month or a day keeps two digits.
fn pad_date(year: Option<&str>, month: &str, day: &str) -> AshraeDate {
    AshraeDate {
        year: year.map(str::to_string),
        month: Some(pad2(month)),
        day: Some(pad2(day)),
    }
}

/// `Builder#pad2` on one value.
fn pad2(value: &str) -> String {
    let digits = value.trim().trim_start_matches('0');
    let number = if digits.is_empty() { "0" } else { digits };
    format!("{number:0>2}")
}

/// Whitespace runs collapse to one space.
fn collapse_whitespace(input: &str) -> String {
    static RUN: OnceLock<Regex> = OnceLock::new();
    RUN.get_or_init(|| Regex::new(r"\s+").expect("a valid pattern"))
        .replace_all(input, " ")
        .to_string()
}

/// The `", and"` / `" and"` separators of an addenda code list fold to
/// `", "`, so a loose list cannot swallow the separator as a code.
fn fold_and_separators(input: &str) -> String {
    static COMMA_AND: OnceLock<Regex> = OnceLock::new();
    static AND: OnceLock<Regex> = OnceLock::new();
    let folded = COMMA_AND
        .get_or_init(|| Regex::new(r"(?i),\s+and\s+").expect("a valid pattern"))
        .replace_all(input, ", ")
        .to_string();
    AND.get_or_init(|| Regex::new(r"(?i)\s+and\s+").expect("a valid pattern"))
        .replace_all(&folded, ", ")
        .to_string()
}

/// `Builder#extract_value`'s trailing behaviour on an optional capture.
trait TrimCapture {
    fn map_and_trim(self) -> Option<String>;
}

impl TrimCapture for Option<&str> {
    fn map_and_trim(self) -> Option<String> {
        let value = self?.trim();
        (!value.is_empty()).then(|| value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{AshraeIdentifier, AshraeKind};
    use serde_json::json;

    fn parse(input: &str) -> AshraeIdentifier {
        AshraeIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_single_document_leaves_key_on_their_number() {
        let id = parse("ASHRAE Standard 100-2015");
        assert_eq!(id.kind, AshraeKind::Standard);
        assert_eq!(id.number.as_deref(), Some("100"));
        assert_eq!(id.year.as_deref(), Some("2015"));
        assert_eq!(id.to_urn(), "urn:ashrae:100:2015:standard");
        let reaffirmed = parse("ASHRAE Standard 100-2015 (RA 2019)");
        assert_eq!(reaffirmed.reaffirmed.as_deref(), Some("2019"));
        assert_eq!(
            reaffirmed.to_urn(),
            "urn:ashrae:100:2015:standard:reaff.2019"
        );
        assert_eq!(reaffirmed.to_human(), "ASHRAE Standard 100-2015 (RA2019)");
        let guideline = parse("ASHRAE Guideline 0-2019");
        assert_eq!(guideline.kind, AshraeKind::Guideline);
        assert_eq!(guideline.to_urn(), "urn:ashrae:0:2019:guideline");
    }

    #[test]
    fn a_joint_face_keeps_its_copublisher_in_the_hash_and_the_urn() {
        let id = parse("ANSI/ASHRAE Standard 135-2020");
        assert_eq!(id.to_human(), "ASHRAE Standard 135-2020");
        assert_eq!(id.to_hash()["copublisher"], "ANSI/ASHRAE");
        assert_eq!(
            id.to_urn(),
            "urn:ashrae:135:2020:standard:copub.ansi/ashrae"
        );
    }

    #[test]
    fn the_supplements_ride_their_base() {
        let addendum = parse("ASHRAE Addendum a to Guideline 1.4-2019");
        assert_eq!(addendum.kind, AshraeKind::Addendum);
        assert_eq!(
            addendum.to_human(),
            "ASHRAE Addendum a to Guideline 1.4-2019"
        );
        assert_eq!(addendum.to_urn(), "urn:ashrae:1.4:2019:guideline:add.a");

        let combined = parse("ASHRAE Addenda a, b, c to Standard 55-2004");
        assert_eq!(combined.addendum_codes.as_deref(), Some("a, b, c"));
        assert_eq!(combined.to_urn(), "urn:ashrae:55:2004:standard:adds.a-b-c");

        let errata = parse("ASHRAE Guideline 0-2005 Errata (September 28, 2011)");
        assert_eq!(
            errata.to_human(),
            "ASHRAE Guideline 0-2005 Errata (September 28, 2011)"
        );
        assert_eq!(
            errata.to_urn(),
            "urn:ashrae:0:2005:guideline:errata.2011-09-28"
        );

        let interpretation = parse("Interpretations for Standard 15.2-2022");
        assert_eq!(
            interpretation.to_urn(),
            "urn:ashrae:15.2:2022:standard:interp"
        );

        let package = parse("ASHRAE Standard 15-2007: Addenda Supplement Package");
        assert_eq!(
            package.to_urn(),
            "urn:ashrae:15:2007:standard:pkg.supplement-package"
        );
    }

    #[test]
    fn a_numeric_errata_date_reads_like_a_written_one() {
        let id = parse("ANSI/ASHRAE Standard 62-2001 Errata (7-17-2003)");
        assert_eq!(
            id.date.as_ref().expect("a date").year.as_deref(),
            Some("2003")
        );
        assert_eq!(
            id.to_human(),
            "ASHRAE Standard 62-2001 Errata (July 17, 2003)"
        );
    }

    #[test]
    fn the_ingestion_normalization_mirrors_the_reference() {
        use super::AshraeIdentifier as Id;
        assert_eq!(
            Id::normalize_input("ASHRAE  Standard 15-2019"),
            "ASHRAE Standard 15-2019"
        );
        assert_eq!(
            Id::normalize_input("ASHRAE 55-2020 (RA   2019)"),
            "ASHRAE 55-2020 (RA 2019)"
        );
        assert_eq!(
            Id::normalize_input("ASHRAE Standard 15-2004."),
            "ASHRAE Standard 15-2004"
        );
        assert_eq!(
            Id::normalize_input("ASHRAE Standard 15-2004 Addenda a, b, and c"),
            "ASHRAE Standard 15-2004 Addenda a, b, c"
        );
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = parse("ASHRAE Addendum a to Standard 15-2013");
        let hash = id.to_hash();
        assert_eq!(
            hash,
            json!({
                "_type": "pubid:ashrae:addendum",
                "base": { "_type": "pubid:ashrae:standard", "number": "15", "year": "2013" },
                "addendum_code": "a",
            })
        );
        let rebuilt = AshraeIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(rebuilt.to_urn(), id.to_urn());
    }

    #[test]
    fn the_urn_parser_rebuilds_the_designation() {
        let id = AshraeIdentifier::parse_urn("urn:ashrae:90.1:2019:standard").expect("urn");
        assert_eq!(id.to_human(), "ASHRAE Standard 90.1-2019");
        assert!(AshraeIdentifier::parse_urn("urn:iso:std:1:2024").is_err());
    }
}
