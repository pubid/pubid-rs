//! The csa flavor: the CSA Group's catalogue — the standards, the SERIES
//! designations, the Canadian Electrical Code (`CSA C22.2 NO. 286:23`), the
//! bundles (`… + A1:15 + A2:21`), the slash and comma combined designations,
//! the packages, and the two adoption wrappers (the national `CAN/CSA-…`
//! Canadian adoption of a CSA document, and `CSA ISO/IEC …`, CSA's adoption
//! of an international standard).
//!
//! The artifact binds one flat map (`has_publisher`, `code`, `no_notation`,
//! `no_number`, `year`, `year_prefix`, `colon_format` / `dash_format`,
//! `reaffirmation_2digit` / `reaffirmation_4digit`, `series`,
//! `series_prefix`, `series_type`, `cec_part`, the `adoption_*` captures of
//! the international-adoption face, `amendment_number`, `package_portion`,
//! `plus_separator`, `comma_separator`) and, for a bundle or a combined
//! designation, the position-indexed `csa_code_part[]` group whose members
//! carry `part_`-prefixed copies of the same captures (the edition-2
//! spelling of the reference's nested `first`/`second`/`third` triple).
//!
//! The flavor layer mirrors `Pubid::Csa::Identifier.parse` plus
//! `Pubid::Csa::Builder`: a pre-parse layer owns everything the grammar
//! cannot see (the `CAN/` and `CAN3-` national wrappers, the `(R2021)`
//! reaffirmation peel, the `CONSOLIDATED` marker, the `CEI` → `IEC` French
//! spelling, the `PACKAGE` materials split, the dash-year detection, and the
//! route that hands an international adoption to the ISO / IEC flavor), and
//! the builder dispatch reads the same keys the reference reads, in the same
//! order.
//!
//! The year is a plain scalar with a *format cluster* around it —
//! `year_format` (the printed separator), `year_prefix` (`M` / `F`), the
//! `french` flag, and `original_year_4digit`, which records whether the
//! input spelled the year in four digits (the renderer folds `20xx` back to
//! two digits unless it did). The same width memory sits on the
//! reaffirmation (`original_reaffirmation_4digit`) and drives the space
//! before `(R…)`: a two-digit printed year and a four-digit reaffirmation
//! take one (`…-03 (R2023)`), everything else glues (`…-M1981(R2013)`).
//!
//! The renders: `CSA B149.1:20`, `CSA A165 SERIES:14 (R2024)`,
//! `CAN/CSA-C22.2 NO. 125-M84 (R2004)`, `CAN3-Z299.0-86 (R2006)`,
//! `CSA C22.1-15 PACKAGE`, `CAN/CSA-B138.1-17/CAN/CSA-B138.2-17 (R2022)`,
//! `CSA ISO/IEC 8824-1:22`. The URNs (`urn:csa:…`) exist for the three
//! single-document classes only — the reference defines no URN shape for a
//! container or an adoption wrapper, so those render none:
//! `urn:csa:csa:B149.1:20`, `urn:csa:csa:C22.2-1:no.1:04:reaff.2009:format.dash`,
//! and the publisher-less code-only face keeps an empty publisher segment
//! (`urn:csa::B651HB:18:format.dash`).

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::artifact::csa_artifact;
use crate::bound::{capture_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every csa tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:csa:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The CSA document classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsaKind {
    /// A plain CSA standard (`CSA B149.1:20`, `CSA Z240:16`).
    Standard,
    /// A SERIES designation (`CSA A165 SERIES:14`, `CSA Z240 MH SERIES:16`).
    Series,
    /// A Canadian Electrical Code document (`CSA C22.2 NO. 286:23`).
    Cec,
    /// The national Canadian adoption wrapper (`CAN/CSA-Z662:23`).
    CanadianAdopted,
    /// CSA's adoption of an international standard (`CSA ISO/IEC 8824-1:22`).
    CsaAdopted,
    /// A standard sold as a package with extra materials.
    Package,
    /// A document consolidated with its amendments (`… + A1:15 + A2:21`).
    Bundled,
    /// Co-equal designations joined by `/` or `, `.
    Combined,
}

impl CsaKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            CsaKind::Standard => "pubid:csa:standard",
            CsaKind::Series => "pubid:csa:series",
            CsaKind::Cec => "pubid:csa:cec",
            CsaKind::CanadianAdopted => "pubid:csa:canadian-adopted",
            CsaKind::CsaAdopted => "pubid:csa:csa-adopted",
            CsaKind::Package => "pubid:csa:package",
            CsaKind::Bundled => "pubid:csa:bundled",
            CsaKind::Combined => "pubid:csa:combined",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:csa:standard" => CsaKind::Standard,
            "pubid:csa:series" => CsaKind::Series,
            "pubid:csa:cec" => CsaKind::Cec,
            "pubid:csa:canadian-adopted" => CsaKind::CanadianAdopted,
            "pubid:csa:csa-adopted" => CsaKind::CsaAdopted,
            "pubid:csa:package" => CsaKind::Package,
            "pubid:csa:bundled" => CsaKind::Bundled,
            "pubid:csa:combined" => CsaKind::Combined,
            _ => return None,
        })
    }

    /// Whether the class is one of the single-document leaves (the classes
    /// that carry the flat attribute table and print a URN).
    pub fn is_single(self) -> bool {
        matches!(self, CsaKind::Standard | CsaKind::Series | CsaKind::Cec)
    }
}

/// A wrapper's base: a nested CSA identifier or a foreign (ISO / IEC)
/// document the international adoption wraps.
#[derive(Debug, Clone, PartialEq)]
pub enum CsaBase {
    /// A nested CSA identifier (a bundle's base, a package's standard, the
    /// document a national adoption wraps).
    Csa(Box<CsaIdentifier>),
    /// The foreign adopted document (`CSA ISO/IEC 8824-1:22`).
    Foreign(Box<crate::conformance::Identifier>),
}

impl CsaBase {
    /// The canonical hash of the wrapped document.
    pub fn to_hash(&self) -> Value {
        match self {
            CsaBase::Csa(id) => id.to_hash(),
            CsaBase::Foreign(id) => id.to_hash(),
        }
    }

    /// The human face of the wrapped document.
    pub fn to_human(&self) -> String {
        match self {
            CsaBase::Csa(id) => id.to_human(),
            CsaBase::Foreign(id) => id.to_human(),
        }
    }

    /// The nested CSA identifier, when the base is one.
    fn as_csa(&self) -> Option<&CsaIdentifier> {
        match self {
            CsaBase::Csa(id) => Some(id),
            CsaBase::Foreign(_) => None,
        }
    }
}

/// A CSA identifier — one of the eight classes. The single-document leaves
/// carry the flat attribute table; the wrappers and containers carry their
/// members on `base` / `bundled_with` / `identifiers` and read the shared
/// spelling attributes (`reaffirmation`, `year_format`) off their own class.
#[derive(Debug, Clone, PartialEq)]
pub struct CsaIdentifier {
    /// The class.
    pub kind: CsaKind,
    /// The document code (`B149.1`, `Z240`, `C22.2-286`); the relaton index
    /// key. On a Cec it is the derived `cec_part`-`no_number` join.
    pub number: Option<String>,
    /// The number after the `NO.` keyword (`286`, `60601-1-6`).
    pub no_number: Option<String>,
    /// The Canadian Electrical Code part (`C22.2`, `C22.3`).
    pub cec_part: Option<String>,
    /// The publication year, always stored four-digit.
    pub year: Option<String>,
    /// The printed year separator (`colon` or `dash`).
    pub year_format: Option<String>,
    /// The year prefix (`M` metric, `F` French).
    pub year_prefix: Option<String>,
    /// Whether the input spelled the year in four digits.
    pub original_year_4digit: bool,
    /// The French-edition flag (`CSA B149.1:F20`).
    pub french: Option<bool>,
    /// The reaffirmation year, always stored four-digit.
    pub reaffirmation: Option<String>,
    /// Whether the input spelled the reaffirmation in four digits.
    pub original_reaffirmation_4digit: bool,
    /// Whether the input printed a publisher token.
    pub has_publisher: Option<bool>,
    /// The series prefix (`MH`, `RV`).
    pub series_prefix: Option<String>,
    /// Whether the SERIES keyword qualified the designation.
    pub series: Option<bool>,
    /// The package portion riding on a single identifier or a combined one.
    pub package: Option<String>,
    /// The publisher prefix the input spelled (`CSA`, `CSA-`,
    /// `CAN/CSA-`, `CAN3-`).
    pub publisher_prefix: Option<String>,
    /// True when the reference printed no publisher at all (`C22.1-15`), so
    /// rendering must not supply the default `CSA`.
    pub code_only: bool,
    /// The wrapped document (the wrappers and the package / bundle).
    pub base: Option<Box<CsaBase>>,
    /// The amendments bundled with the base.
    pub bundled_with: Vec<CsaIdentifier>,
    /// The co-equal designations of a combined identifier.
    pub identifiers: Vec<CsaIdentifier>,
    /// The package materials description.
    pub package_materials: Option<String>,
    /// The package keyword variant (always `PACKAGE` today).
    pub package_keyword: Option<String>,
    /// Whether the materials follow the PACKAGE keyword.
    pub materials_after_keyword: bool,
    /// The combined separator (`/` or `, `).
    pub separator: String,
}

impl CsaIdentifier {
    /// An empty identifier of the given class.
    fn empty(kind: CsaKind) -> Self {
        CsaIdentifier {
            kind,
            number: None,
            no_number: None,
            cec_part: None,
            year: None,
            year_format: None,
            year_prefix: None,
            original_year_4digit: false,
            french: None,
            reaffirmation: None,
            original_reaffirmation_4digit: false,
            has_publisher: None,
            series_prefix: None,
            series: None,
            package: None,
            publisher_prefix: None,
            code_only: false,
            base: None,
            bundled_with: Vec::new(),
            identifiers: Vec::new(),
            package_materials: None,
            package_keyword: None,
            materials_after_keyword: true,
            separator: "/".to_string(),
        }
    }

    /// Parse an input through the vendored artifact plus the flavor's
    /// pre-parse layer (`Pubid::Csa::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        parse_csa(input, 0)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = CsaKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not a csa class: {tag:?}"),
        })?;
        let mut id = Self::empty(kind);
        if !kind.is_single() {
            id.reaffirmation = optional_hash_str(hash, "reaffirmation").map(str::to_string);
            id.original_reaffirmation_4digit = hash
                .get("original_reaffirmation_4digit")
                .and_then(Value::as_bool)
                == Some(true);
            id.year_format = optional_hash_str(hash, "year_format").map(str::to_string);
            id.base = match hash.get("base") {
                None | Some(Value::Null) => None,
                Some(base) => Some(Box::new(base_from_hash(base)?)),
            };
            match kind {
                CsaKind::CanadianAdopted => {}
                CsaKind::CsaAdopted => {
                    id.publisher_prefix =
                        optional_hash_str(hash, "publisher_prefix").map(str::to_string);
                }
                CsaKind::Package => {
                    id.package_materials =
                        optional_hash_str(hash, "package_materials").map(str::to_string);
                    id.package_keyword =
                        optional_hash_str(hash, "package_keyword").map(str::to_string);
                    id.materials_after_keyword = match hash.get("materials_after_keyword") {
                        None | Some(Value::Null) => true,
                        Some(Value::Bool(flag)) => *flag,
                        Some(_) => {
                            return Err(Error::InvalidHash {
                                detail: "materials_after_keyword is not a boolean".to_string(),
                            })
                        }
                    };
                }
                CsaKind::Bundled => {
                    id.bundled_with = match hash.get("bundled_with") {
                        None | Some(Value::Null) => Vec::new(),
                        Some(Value::Array(items)) => items
                            .iter()
                            .map(Self::from_hash)
                            .collect::<Result<Vec<_>>>()?,
                        Some(_) => {
                            return Err(Error::InvalidHash {
                                detail: "bundled_with is not an array".to_string(),
                            })
                        }
                    };
                }
                CsaKind::Combined => {
                    id.identifiers = match hash.get("identifiers") {
                        Some(Value::Array(items)) => items
                            .iter()
                            .map(Self::from_hash)
                            .collect::<Result<Vec<_>>>()?,
                        _ => {
                            return Err(Error::InvalidHash {
                                detail: "a combined record carries no identifiers".to_string(),
                            })
                        }
                    };
                    id.package = optional_hash_str(hash, "package").map(str::to_string);
                    id.separator = optional_hash_str(hash, "separator")
                        .unwrap_or("/")
                        .to_string();
                }
                _ => {}
            }
            return Ok(id);
        }

        // The single-document leaves.
        id.number = optional_hash_str(hash, "number").map(str::to_string);
        id.no_number = optional_hash_str(hash, "no_number").map(str::to_string);
        id.cec_part = optional_hash_str(hash, "cec_part").map(str::to_string);
        id.year = optional_hash_str(hash, "year").map(str::to_string);
        id.year_format = optional_hash_str(hash, "year_format").map(str::to_string);
        id.year_prefix = optional_hash_str(hash, "year_prefix").map(str::to_string);
        id.original_year_4digit =
            hash.get("original_year_4digit").and_then(Value::as_bool) == Some(true);
        id.french = hash.get("french").and_then(Value::as_bool);
        id.reaffirmation = optional_hash_str(hash, "reaffirmation").map(str::to_string);
        id.original_reaffirmation_4digit = hash
            .get("original_reaffirmation_4digit")
            .and_then(Value::as_bool)
            == Some(true);
        id.has_publisher = hash.get("has_publisher").and_then(Value::as_bool);
        id.series_prefix = optional_hash_str(hash, "series_prefix").map(str::to_string);
        id.series = hash.get("series").and_then(Value::as_bool);
        id.package = optional_hash_str(hash, "package").map(str::to_string);
        id.publisher_prefix = optional_hash_str(hash, "publisher_prefix").map(str::to_string);
        id.code_only = hash.get("code_only").and_then(Value::as_bool) == Some(true);
        // `Cec#number` derives from its two halves, so the stored value and
        // the derived one must agree.
        if kind == CsaKind::Cec {
            id.number = cec_number(id.cec_part.as_deref(), id.no_number.as_deref()).or(id.number);
        }
        Ok(id)
    }

    /// The canonical hash: the flat `key_value` shape for the
    /// single-document leaves (every nil, false-default and `/`-default
    /// dropped), the container shape for the rest.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if self.kind.is_single() {
            put(&mut object, "number", &self.number);
            put(&mut object, "no_number", &self.no_number);
            put(&mut object, "year", &self.year);
            put(&mut object, "year_format", &self.year_format);
            put(&mut object, "year_prefix", &self.year_prefix);
            put_flag(
                &mut object,
                "original_year_4digit",
                self.original_year_4digit,
            );
            put_flag(&mut object, "french", self.french == Some(true));
            put(&mut object, "reaffirmation", &self.reaffirmation);
            put_flag(
                &mut object,
                "original_reaffirmation_4digit",
                self.original_reaffirmation_4digit,
            );
            put_flag(
                &mut object,
                "has_publisher",
                self.has_publisher == Some(true),
            );
            put(&mut object, "series_prefix", &self.series_prefix);
            put_flag(&mut object, "series", self.series == Some(true));
            put(&mut object, "package", &self.package);
            put(&mut object, "publisher_prefix", &self.publisher_prefix);
            put_flag(&mut object, "code_only", self.code_only);
            put(&mut object, "cec_part", &self.cec_part);
            return Value::Object(object);
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        if self.kind == CsaKind::Bundled && !self.bundled_with.is_empty() {
            object.insert(
                "bundled_with".into(),
                Value::Array(
                    self.bundled_with
                        .iter()
                        .map(CsaIdentifier::to_hash)
                        .collect(),
                ),
            );
        }
        if self.kind == CsaKind::Combined && !self.identifiers.is_empty() {
            object.insert(
                "identifiers".into(),
                Value::Array(
                    self.identifiers
                        .iter()
                        .map(CsaIdentifier::to_hash)
                        .collect(),
                ),
            );
        }
        put(&mut object, "reaffirmation", &self.reaffirmation);
        put_flag(
            &mut object,
            "original_reaffirmation_4digit",
            self.original_reaffirmation_4digit,
        );
        put(&mut object, "year_format", &self.year_format);
        match self.kind {
            CsaKind::CsaAdopted => {
                put(&mut object, "publisher_prefix", &self.publisher_prefix);
            }
            CsaKind::Package => {
                put(&mut object, "package_materials", &self.package_materials);
                put(&mut object, "package_keyword", &self.package_keyword);
                if !self.materials_after_keyword {
                    object.insert("materials_after_keyword".into(), Value::Bool(false));
                }
            }
            CsaKind::Combined => {
                put(&mut object, "package", &self.package);
                if self.separator != "/" {
                    object.insert("separator".into(), self.separator.clone().into());
                }
            }
            _ => {}
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Csa::Renderer` for the
    /// single-document leaves, the class's own `to_s` for the rest).
    pub fn to_human(&self) -> String {
        match self.kind {
            CsaKind::Series => self.render_series(),
            CsaKind::Cec => self.render_cec(),
            CsaKind::Standard => self.render_base(),
            CsaKind::CanadianAdopted => self.render_canadian_adopted(),
            CsaKind::CsaAdopted => self.render_csa_adopted(),
            CsaKind::Package => self.render_package(),
            CsaKind::Bundled => self.render_bundled(),
            CsaKind::Combined => self.render_combined(),
        }
    }

    /// The `urn:csa:…` URN (`Pubid::Csa::UrnGenerator`). Only the three
    /// single-document classes have one: the reference's generator reads
    /// `publisher_prefix` / `number` straight off the identifier, which a
    /// container does not carry, so it renders none.
    pub fn to_urn(&self) -> Option<String> {
        if !self.kind.is_single() {
            return None;
        }
        let mut parts = vec!["urn".to_string(), "csa".to_string()];
        parts.push(if self.code_only {
            String::new()
        } else {
            match &self.publisher_prefix {
                Some(prefix) => prefix.to_lowercase(),
                None => "csa".to_string(),
            }
        });
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if let Some(no_number) = &self.no_number {
            parts.push(format!("no.{no_number}"));
        }
        if self.series == Some(true) {
            parts.push("series.true".to_string());
        }
        if let Some(series_prefix) = &self.series_prefix {
            parts.push(format!("series.{series_prefix}"));
        }
        if let Some(year) = &self.year {
            let mut year = year.clone();
            if year.len() == 4 && year.starts_with("20") {
                year = year[2..].to_string();
            }
            if let Some(prefix) = &self.year_prefix {
                year = format!("{prefix}{year}");
            }
            parts.push(year);
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            parts.push(format!("reaff.{reaffirmation}"));
        }
        if let Some(package) = &self.package {
            parts.push(format!("pkg.{package}"));
        }
        if self.year_format.as_deref() == Some("dash") {
            parts.push("format.dash".to_string());
        }
        if self.french == Some(true) {
            parts.push("french".to_string());
        }
        Some(parts.join(":"))
    }

    // -----------------------------------------------------------------
    // The single-document renders
    // -----------------------------------------------------------------

    /// `Renderer#publisher_prefix_for`: the printed publisher, `""` for a
    /// code-only identifier, the default `CSA` otherwise.
    fn publisher_prefix_for(&self) -> String {
        if self.code_only {
            return String::new();
        }
        self.publisher_prefix.clone().unwrap_or("CSA".to_string())
    }

    /// `Renderer#render_base` (`CSA B149.1:20`, `CAN/CSA-C22.2-05`).
    fn render_base(&self) -> String {
        let prefix = self.publisher_prefix_for();
        let mut parts: Vec<String> = Vec::new();
        if !prefix.is_empty() {
            parts.push(prefix.clone());
        }
        let mut code_part = self.number.clone().unwrap_or_default();
        if let Some(no_number) = &self.no_number {
            code_part.push_str(&format!(" NO. {no_number}"));
        }
        if let Some(series_prefix) = &self.series_prefix {
            code_part.push_str(&format!(" {series_prefix} SERIES"));
        } else if self.series == Some(true) {
            code_part.push_str(" SERIES");
        }
        if !code_part.is_empty() {
            parts.push(code_part);
        }
        if self.year.is_some() && !parts.is_empty() {
            let year_portion = self.year_portion();
            let last = parts.len() - 1;
            parts[last].push_str(&year_portion);
        }
        let mut result = if !prefix.is_empty() && prefix.ends_with('-') {
            parts.join("")
        } else {
            parts.join(" ")
        };
        if let Some(reaffirmation) = &self.reaffirmation {
            if !reaffirmation.is_empty() {
                result.push_str(&self.render_reaffirmation(self.original_year_4digit));
            }
        }
        if let Some(package) = &self.package {
            result.push_str(package);
        }
        result
    }

    /// `Renderer#render_series` (`CSA A165 SERIES:14`, `CSA Z240 MH SERIES:16`).
    fn render_series(&self) -> String {
        let prefix = self.publisher_prefix_for();
        let mut result = if prefix.is_empty() {
            String::new()
        } else if prefix.ends_with('-') {
            prefix
        } else {
            format!("{prefix} ")
        };
        result.push_str(self.number.as_deref().unwrap_or_default());
        result.push(' ');
        if let Some(series_prefix) = &self.series_prefix {
            if !series_prefix.is_empty() {
                result.push_str(&format!("{series_prefix} "));
            }
        }
        result.push_str("SERIES");
        if self.year.is_some() {
            result.push_str(&self.series_year_portion());
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            if !reaffirmation.is_empty() {
                result.push_str(&self.render_reaffirmation(false));
            }
        }
        result
    }

    /// `Renderer#render_cec` (`CSA C22.2 NO. 286:23`).
    fn render_cec(&self) -> String {
        let prefix = self.publisher_prefix_for();
        let needs_space = !prefix.ends_with('-');
        let mut parts: Vec<String> = Vec::new();
        if !prefix.is_empty() {
            parts.push(prefix.clone());
        }
        if let Some(cec_part) = &self.cec_part {
            parts.push(cec_part.clone());
        }
        parts.push("NO.".to_string());
        if let Some(no_number) = &self.no_number {
            parts.push(no_number.clone());
        }
        let mut result = if prefix.is_empty() || needs_space {
            parts.join(" ")
        } else if parts.len() <= 2 {
            parts.join("")
        } else {
            let head = parts[0].clone();
            format!("{head}{}", parts[1..].join(" "))
        };
        if let Some(year) = &self.year {
            let separator = if self.year_format.as_deref() == Some("dash") {
                "-"
            } else {
                ":"
            };
            let mut year_part = separator.to_string();
            let display = if year.len() == 4 && (year.starts_with("20") || year.starts_with("19")) {
                year[2..].to_string()
            } else {
                year.clone()
            };
            match &self.year_prefix {
                Some(prefix) => year_part.push_str(&format!("{prefix}{display}")),
                None if self.french == Some(true)
                    && self.year_format.as_deref() != Some("dash") =>
                {
                    year_part.push_str(&format!("F{display}"))
                }
                None => year_part.push_str(&display),
            }
            result.push_str(&year_part);
        }
        if let Some(reaffirmation) = &self.reaffirmation {
            if !reaffirmation.is_empty() {
                result.push_str(&self.render_reaffirmation(false));
            }
        }
        result
    }

    /// The year and its printed separator: `-` when the format is dash,
    /// `:` otherwise, then the `M` / `F` prefix and the folded year.
    fn year_portion(&self) -> String {
        let separator = if self.year_format.as_deref() == Some("dash") {
            "-"
        } else {
            ":"
        };
        let mut part = separator.to_string();
        match &self.year_prefix {
            Some(prefix) => part.push_str(prefix),
            None if self.french == Some(true) && self.year_format.as_deref() != Some("dash") => {
                part.push('F')
            }
            None => {}
        }
        part.push_str(&display_year(self));
        part
    }

    /// `Renderer#series_year_portion`: the series render folds only `20xx`
    /// back to two digits (a `19xx` year prints in full).
    fn series_year_portion(&self) -> String {
        let Some(year) = &self.year else {
            return String::new();
        };
        let separator = if self.year_format.as_deref() == Some("dash") {
            "-"
        } else {
            ":"
        };
        let mut part = separator.to_string();
        match &self.year_prefix {
            Some(prefix) => part.push_str(prefix),
            None if self.french == Some(true) && self.year_format.as_deref() != Some("dash") => {
                part.push('F')
            }
            None => {}
        }
        if year.len() == 4 && year.starts_with("20") {
            part.push_str(&year[2..]);
        } else {
            part.push_str(year);
        }
        part
    }

    /// `Renderer#render_reaffirmation`: the stored four-digit reaffirmation
    /// folds back to two digits unless the input spelled it in four, and the
    /// space appears only when the *printed* year is two digits wide.
    fn render_reaffirmation(&self, year_prints_4digit: bool) -> String {
        let value = self.reaffirmation.clone().unwrap_or_default();
        let was_4digit = self.original_reaffirmation_4digit;
        let reaffirmation = if was_4digit {
            value
        } else if value.len() == 4 && (value.starts_with("19") || value.starts_with("20")) {
            value[2..].to_string()
        } else {
            value
        };
        if year_prints_4digit || !was_4digit {
            format!("(R{reaffirmation})")
        } else {
            format!(" (R{reaffirmation})")
        }
    }

    // -----------------------------------------------------------------
    // The wrapper and container renders
    // -----------------------------------------------------------------

    /// `CanadianAdopted#to_s` (`CAN/CSA-Z662:23`, `CAN3-Z299.0-86`).
    fn render_canadian_adopted(&self) -> String {
        let base = self.base.as_deref().and_then(CsaBase::as_csa);
        let base_prefix = base.and_then(|base| base.publisher_prefix.as_deref());
        let is_series = base.is_some_and(|base| base.kind == CsaKind::Series);
        let base_human = self
            .base
            .as_deref()
            .map(CsaBase::to_human)
            .unwrap_or_default();
        let mut result = match base_prefix {
            Some("CAN3-") => base_human,
            Some("CAN/CSA-") if is_series => base_human,
            _ => format!("CAN/{base_human}"),
        };
        let base_reaffirms = base.is_some_and(|base| base.reaffirmation.is_some());
        if let Some(reaffirmation) = &self.reaffirmation {
            if !base_reaffirms {
                let year_was_2digit = base.is_none_or(|base| !base.original_year_4digit);
                let was_4digit = self.original_reaffirmation_4digit;
                let spelled = if was_4digit {
                    reaffirmation.clone()
                } else if reaffirmation.len() == 4
                    && (reaffirmation.starts_with("19") || reaffirmation.starts_with("20"))
                {
                    reaffirmation[2..].to_string()
                } else {
                    reaffirmation.clone()
                };
                if year_was_2digit && was_4digit {
                    result.push_str(&format!(" (R{spelled})"));
                } else {
                    result.push_str(&format!("(R{spelled})"));
                }
            }
        }
        result
    }

    /// `CsaAdopted#to_s`: the wrapped international document with its years
    /// folded to two digits and its amendments respelled (`/A1:22`).
    fn render_csa_adopted(&self) -> String {
        let base_human = self
            .base
            .as_deref()
            .map(CsaBase::to_human)
            .unwrap_or_default();
        let mut base_str = base_human;
        if let Some(year) = four_digit_year(&base_str) {
            if year.starts_with("20") || year.starts_with("19") {
                base_str = base_str.replacen(&format!(":{year}"), &format!(":{}", &year[2..]), 1);
            }
        }
        base_str = fold_amendments(&base_str);
        let mut result = match &self.publisher_prefix {
            Some(prefix) if prefix.ends_with('-') => format!("{prefix}{base_str}"),
            _ => format!("CSA {base_str}"),
        };
        if let Some(reaffirmation) = &self.reaffirmation {
            result.push_str(&format!(" (R{reaffirmation})"));
        }
        result
    }

    /// `Package#to_s` (`CSA Z662:23 PACKAGE INCLUDES: +1 (PDF & ESA)`).
    fn render_package(&self) -> String {
        let mut result = self
            .base
            .as_deref()
            .map(CsaBase::to_human)
            .unwrap_or_default();
        match &self.package_materials {
            Some(materials) if !materials.is_empty() => {
                if self.materials_after_keyword {
                    result.push_str(" PACKAGE");
                    result.push_str(&format!(" {materials}"));
                } else if trailing_package().is_match(materials) {
                    result.push_str(&format!(" {materials}"));
                } else {
                    result.push_str(&format!(" {materials}"));
                    result.push_str(&format!(
                        " {}",
                        self.package_keyword.as_deref().unwrap_or("PACKAGE")
                    ));
                }
            }
            _ => result.push_str(" PACKAGE"),
        }
        result
    }

    /// `Bundled#to_s` (`CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21`).
    fn render_bundled(&self) -> String {
        let base = self.base.as_deref().and_then(CsaBase::as_csa);
        let mut parts = Vec::new();
        match base {
            Some(base) if base.kind == CsaKind::Cec => {
                // A bundle renders a Cec base through its normalized code,
                // with no `NO.` (bundled.rb).
                let prefix = base.publisher_prefix.clone().unwrap_or("CSA".to_string());
                let head = if prefix.ends_with('-') {
                    prefix
                } else {
                    format!("{prefix} ")
                };
                let year_display = base.year.as_deref().map(|year| {
                    if year.len() == 4 && year.starts_with("20") {
                        year[2..].to_string()
                    } else {
                        year.to_string()
                    }
                });
                parts.push(format!(
                    "{head}{}:{}",
                    base.number.as_deref().unwrap_or_default(),
                    year_display.unwrap_or_default()
                ));
            }
            _ => parts.push(
                self.base
                    .as_deref()
                    .map(CsaBase::to_human)
                    .unwrap_or_default(),
            ),
        }
        for bundled in &self.bundled_with {
            let mut part = bundled.number.clone().unwrap_or_default();
            if bundled.year.is_some() {
                part.push_str(&bundled.year_portion());
            }
            parts.push(part);
        }
        let mut result = parts.join(" + ");
        if let Some(reaffirmation) = &self.reaffirmation {
            let year_was_2digit = base.is_none_or(|base| !base.original_year_4digit);
            let was_4digit = reaffirmation.len() == 4
                && (reaffirmation.starts_with("19") || reaffirmation.starts_with("20"));
            if year_was_2digit && was_4digit {
                result.push_str(&format!(" (R{reaffirmation})"));
            } else {
                result.push_str(&format!("(R{reaffirmation})"));
            }
        }
        result
    }

    /// `Combined#to_s` (`CSA A23.1:24/CSA A23.2:24`).
    fn render_combined(&self) -> String {
        let parts: Vec<String> = if self.separator == ", " {
            self.identifiers
                .iter()
                .map(CsaIdentifier::to_human)
                .collect()
        } else {
            self.identifiers
                .iter()
                .enumerate()
                .map(|(index, id)| {
                    if index == 0 {
                        id.to_human()
                    } else {
                        render_continuation(id)
                    }
                })
                .collect()
        };
        let mut result = parts.join(&self.separator);
        if let Some(reaffirmation) = &self.reaffirmation {
            let year_was_2digit = self
                .identifiers
                .first()
                .is_none_or(|primary| !primary.original_year_4digit);
            let was_4digit = reaffirmation.len() == 4
                && (reaffirmation.starts_with("19") || reaffirmation.starts_with("20"));
            if year_was_2digit && was_4digit {
                result.push_str(&format!(" (R{reaffirmation})"));
            } else {
                result.push_str(&format!("(R{reaffirmation})"));
            }
        }
        if let Some(package) = &self.package {
            result.push_str(package);
        }
        result
    }
}

/// `Cec#number`: the document code synthesized from its two halves.
fn cec_number(cec_part: Option<&str>, no_number: Option<&str>) -> Option<String> {
    match (cec_part, no_number) {
        (Some(cec_part), Some(no_number)) => Some(format!("{cec_part}-{no_number}")),
        _ => None,
    }
}

/// `Combined#render_continuation`: a slash-joined trailing designation
/// prints bare unless it spelled a publisher of its own.
fn render_continuation(id: &CsaIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    if id.has_publisher == Some(true) {
        parts.push(id.publisher_prefix.clone().unwrap_or("CSA".to_string()));
    }
    let mut code_part = id.number.clone().unwrap_or_default();
    if let Some(no_number) = &id.no_number {
        code_part.push_str(&format!(" NO. {no_number}"));
    }
    if let Some(series_prefix) = &id.series_prefix {
        code_part.push_str(&format!(" {series_prefix} SERIES"));
    } else if id.series == Some(true) {
        code_part.push_str(" SERIES");
    }
    if id.year.is_some() {
        code_part.push_str(&id.year_portion());
    }
    if !code_part.is_empty() {
        parts.push(code_part);
    }
    if id.has_publisher == Some(true) && parts.len() > 1 {
        let prefix = parts[0].clone();
        if prefix.ends_with('-') {
            format!("{prefix}{}", parts[1..].join(" "))
        } else {
            parts.join(" ")
        }
    } else {
        parts.join(" ")
    }
}

/// `Renderer`'s printed year: four digits only when the input spelled them
/// so, else the last two of a `19xx` / `20xx` year.
fn display_year(id: &CsaIdentifier) -> String {
    let year = id.year.as_deref().unwrap_or_default();
    if id.original_year_4digit {
        return year.to_string();
    }
    if let Some(prefix) = &id.year_prefix {
        if (prefix == "M" || prefix == "F") && year.len() == 4 && year.starts_with("19") {
            return year[2..].to_string();
        }
    }
    if year.len() == 4 && (year.starts_with("20") || year.starts_with("19")) {
        return year[2..].to_string();
    }
    year.to_string()
}

/// The first `:NNNN` year of a rendered international document.
fn four_digit_year(text: &str) -> Option<&str> {
    let index = text.find(':')?;
    let tail = &text[index + 1..];
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    if digits.len() == 4 {
        Some(&tail[..4])
    } else {
        None
    }
}

/// `CsaAdopted#to_s`'s `/Amd 1:2022` → `/A1:22` rewrite.
fn fold_amendments(text: &str) -> String {
    let re = amendment_re();
    re.replace_all(text, |caps: &regex::Captures| {
        let number = &caps[1];
        let separator = &caps[2];
        let year = &caps[3];
        let year = if year.len() == 4 && (year.starts_with("20") || year.starts_with("19")) {
            &year[2..]
        } else {
            year
        };
        format!("/A{number}{separator}{year}")
    })
    .into_owned()
}

fn put(object: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        if !value.is_empty() {
            object.insert(key.to_string(), value.clone().into());
        }
    }
}

fn put_flag(object: &mut Map<String, Value>, key: &str, value: bool) {
    if value {
        object.insert(key.to_string(), Value::Bool(true));
    }
}

/// A nested `base`: a CSA identifier when its tag says so, a foreign
/// document otherwise.
fn base_from_hash(hash: &Value) -> Result<CsaBase> {
    let tag = hash
        .get("_type")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::InvalidHash {
            detail: "missing _type on a nested base".to_string(),
        })?;
    if tag.starts_with(KIND_PREFIX) {
        return Ok(CsaBase::Csa(Box::new(CsaIdentifier::from_hash(hash)?)));
    }
    Ok(CsaBase::Foreign(Box::new(
        crate::conformance::Identifier::from_hash(hash)?,
    )))
}

// ---------------------------------------------------------------------------
// The pre-parse layer (`Pubid::Csa::Identifier.parse` + `Pubid::Csa::Parser`)
// ---------------------------------------------------------------------------

/// The CSA flavor's parse entry (the reference's
/// `Pubid::Csa::Identifier.parse`): a CSA-led CSA/ASME dual designation
/// (`CSA B44.1-11/ASME A17.5:2011`, relaton-data-bsi#2 / pubid-grammar#226)
/// reorders onto the ASME-led canonical and routes to the ASME flavor's
/// parser; every other input goes through the CSA parse.
pub fn parse_entry(input: &str) -> Result<crate::conformance::Identifier> {
    use std::sync::LazyLock;
    static CSA_ASME_DUAL: LazyLock<regex::Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\A(CSA .+?)/(ASME .+)\z"));
    if let Some(caps) = CSA_ASME_DUAL.captures(input) {
        let reordered = format!("{}/{}", &caps[2], &caps[1]);
        return crate::asme::AsmeIdentifier::parse(&reordered)
            .map(crate::conformance::Identifier::Asme);
    }
    parse_csa(input, 0).map(crate::conformance::Identifier::Csa)
}

/// `Pubid::Csa::Identifier.parse`: the comment / non-standard filters, the
/// national and international adoption wrappers, the package split, then the
/// plain grammar path.
fn parse_csa(input: &str, depth: u32) -> Result<CsaIdentifier> {
    if depth > 8 {
        return Err(Error::InvalidHash {
            detail: format!("CSA wrapper nesting too deep: {input:?}"),
        });
    }
    // Filter out comments and non-standards (memberships, courses).
    if input.starts_with('#') {
        return Err(Error::InvalidHash {
            detail: format!("Not a CSA identifier (comment): {input}"),
        });
    }
    if non_standard_re().is_match(input) {
        return Err(Error::InvalidHash {
            detail: format!("Not a CSA standard: {input}"),
        });
    }
    // Normalize CEI to IEC (the French spelling).
    let input = input.replace("CEI/IEC", "IEC");
    let input = cei_re().replace_all(&input, "IEC").into_owned();

    // Detect the CAN/ wrapper (the national Canadian adoption).
    if let Some(wrapped) = input.strip_prefix("CAN/") {
        // A bundle or a combined designation keeps its own shape: the
        // wrapper only lends its prefix to the parts.
        if wrapped.contains('+')
            || (wrapped.contains('/') && spaced_csa_dash_re().is_match(wrapped))
            || (wrapped.contains('/') && wrapped.matches("CSA-").count() > 1)
        {
            let mut normalized = if let Some(rest) = wrapped.strip_prefix("CSA-") {
                format!("CSA {rest}")
            } else {
                wrapped.to_string()
            };
            normalized = normalized
                .replace("CAN/CSA-", "CSA ")
                .replace("CAN3-", "CSA ");
            normalized = collapse_spaces(&normalized);
            let tree = parse_tree(&normalized)?;
            let mut result = build_tree(tree)?;
            set_publisher_prefix(&mut result, "CAN/CSA-");
            // The wrapper lends its reaffirmation to the class it built —
            // every CSA class but the package declares the attribute.
            if let Some(year) = four_digit_reaffirmation(wrapped) {
                if result.kind != CsaKind::Package {
                    result.reaffirmation = Some(year);
                }
            }
            return Ok(result);
        }

        // A single document wrapped in the national adoption.
        let (reaffirm_year, reaffirmation_was_4digit, stripped) = extract_reaffirmation(wrapped);
        let original_prefix = if stripped.starts_with("CSA-") {
            Some("CSA-")
        } else if stripped.starts_with("CSA ") {
            Some("CSA")
        } else {
            None
        };
        let normalized = if let Some(rest) = stripped.strip_prefix("CSA-") {
            format!("CSA {rest}")
        } else {
            stripped.clone()
        };
        let mut base = parse_csa(&normalized, depth + 1)?;
        // The prefix lands on the classes that declare the attribute (the
        // single-document leaves and the international adoption wrapper);
        // a container keeps what the recursive parse injected.
        if base.kind.is_single() || base.kind == CsaKind::CsaAdopted {
            if base.kind == CsaKind::Series {
                base.publisher_prefix = Some("CAN/CSA-".to_string());
            } else if let Some(prefix) = original_prefix {
                base.publisher_prefix = Some(prefix.to_string());
            }
        }
        if let Some(year) = reaffirm_year.clone() {
            base.reaffirmation = Some(year.clone());
            if base.kind != CsaKind::Package {
                base.original_reaffirmation_4digit = reaffirmation_was_4digit;
            }
        }
        let mut result = CsaIdentifier::empty(CsaKind::CanadianAdopted);
        result.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
        if let Some(year) = reaffirm_year {
            result.reaffirmation = Some(year);
        }
        return Ok(result);
    }

    // Detect the CAN3- wrapper (the historical Canadian adoption).
    if let Some(rest) = input.strip_prefix("CAN3-") {
        let wrapped = format!("CSA {rest}");
        let has_dash_year = dash_year_re().is_match(&wrapped);
        let (reaffirm_year, reaffirmation_was_4digit, stripped) = extract_reaffirmation(&wrapped);
        let mut base = parse_csa(&stripped, depth + 1)?;
        if has_dash_year && base.kind != CsaKind::Package {
            base.year_format = Some("dash".to_string());
            if base.kind.is_single() {
                base.original_year_4digit = false;
            }
        }
        if base.kind == CsaKind::Series {
            base.publisher_prefix = Some("CAN3-".to_string());
            base.reaffirmation = reaffirm_year.clone();
            base.original_reaffirmation_4digit = reaffirmation_was_4digit;
            return Ok(base);
        }
        if base.kind.is_single() || base.kind == CsaKind::CsaAdopted {
            base.publisher_prefix = Some("CAN3-".to_string());
        }
        if let Some(year) = reaffirm_year.clone() {
            base.reaffirmation = Some(year);
            if base.kind != CsaKind::Package {
                base.original_reaffirmation_4digit = reaffirmation_was_4digit;
            }
        }
        let mut result = CsaIdentifier::empty(CsaKind::CanadianAdopted);
        result.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
        if let Some(year) = reaffirm_year {
            result.reaffirmation = Some(year);
        }
        return Ok(result);
    }

    // Detect CSA's adoption of an international standard.
    if international_adoption_re().is_match(&input) {
        // The wrapped standard is everything after the `CSA ` heading.
        let wrapped = input.strip_prefix("CSA ").unwrap_or(&input).to_string();
        let (reaffirm_year, _, stripped) = extract_reaffirmation(&wrapped);
        let mut wrapped = stripped;
        // The two-digit year becomes four for the external parser.
        if let Some(two) = short_year_re().captures(&wrapped) {
            let two = &two[1];
            let full = if two.parse::<u32>().unwrap_or(99) < 50 {
                format!("20{two}")
            } else {
                format!("19{two}")
            };
            wrapped = wrapped.replacen(&format!(":{two}"), &format!(":{full}"), 1);
        }
        // The CSA amendment face becomes the ISO/IEC one.
        wrapped = expand_amendments(&wrapped);
        let base = parse_external_standard(&wrapped).ok_or_else(|| Error::InvalidHash {
            detail: format!("Unparseable adopted standard: {input}"),
        })?;
        let mut result = CsaIdentifier::empty(CsaKind::CsaAdopted);
        result.base = Some(Box::new(CsaBase::Foreign(Box::new(base))));
        if let Some(year) = reaffirm_year {
            result.reaffirmation = Some(year);
        }
        return Ok(result);
    }

    // Detect the packages.
    if package_keyword_re().is_match(&input) {
        return build_package(&input, depth);
    }

    // The plain grammar path.
    let has_dash_year = dash_year_re().is_match(&input);
    let normalized = input.replace("CAN/CSA-", "CSA ").replace("CAN3-", "CSA ");
    let tree = parse_tree(&normalized)?;
    let mut result = build_tree(tree)?;
    let publisher_prefix = if input.starts_with("CAN/CSA-") {
        Some("CAN/CSA-")
    } else if input.starts_with("CAN3-") {
        Some("CAN3-")
    } else if input.starts_with("CSA ") {
        Some("CSA")
    } else {
        None
    };
    if let Some(prefix) = publisher_prefix {
        set_publisher_prefix(&mut result, prefix);
    }
    if has_dash_year && result.year_format.is_none() {
        result.year_format = Some("dash".to_string());
    }
    Ok(result)
}

/// The package split: the base document, then the materials — before or
/// after the PACKAGE keyword (`Pubid::Csa::Identifier.parse`'s package
/// branch).
fn build_package(input: &str, depth: u32) -> Result<CsaIdentifier> {
    let mut base_input: Option<String> = None;
    let mut package_materials: Option<String> = None;
    let mut materials_after = true;

    if let Some(matched) = package_after_re().find(input) {
        let index = matched.end();
        base_input = Some(input[..matched.start()].trim().to_string());
        package_materials = Some(input[index..].trim().to_string());
        package_materials = package_materials.map(|materials| {
            let materials = package_after_re().replace(&materials, "").to_string();
            materials.trim().to_string()
        });
    } else if package_year_then_re().is_match(input) {
        if let Some(year_match) = year_token_re().find(input) {
            let (head, tail) = input.split_at(year_match.end());
            if combined_comma_re().is_match(input) {
                if let Some(caps) = package_combined_re().captures(input) {
                    base_input = Some(caps[1].trim().to_string());
                    package_materials = Some(format!("{} Package", caps[2].trim()));
                } else {
                    base_input = Some(head.trim().to_string());
                    package_materials = Some(tail.trim().to_string());
                }
            } else {
                base_input = Some(head.trim().to_string());
                package_materials = Some(tail.trim().to_string());
            }
            materials_after = false;
        }
    } else if let Some(caps) = package_trailing_re().captures(input) {
        base_input = Some(caps[1].trim().to_string());
        package_materials = Some(String::new());
    }

    let Some(base_text) = base_input else {
        // The fallback: walk progressively longer prefixes and keep the
        // longest that parses.
        let tokens: Vec<&str> = input.split_whitespace().collect();
        let mut acc = String::new();
        for token in &tokens {
            if token.eq_ignore_ascii_case("PACKAGE") {
                break;
            }
            let test_input = if acc.is_empty() {
                (*token).to_string()
            } else {
                format!("{acc} {token}")
            };
            if try_parse(&test_input, depth).is_none() {
                break;
            }
            acc = test_input;
        }
        if acc.is_empty() {
            return Err(Error::InvalidHash {
                detail: format!("Unparseable package base: {input}"),
            });
        }
        if acc.len() < input.len() {
            let materials = input[acc.len()..].trim();
            let materials = package_trailing_re().replace(materials, "").to_string();
            let materials = materials.trim().to_string();
            materials_after = !materials.is_empty();
            package_materials = Some(materials);
        }
        base_input = Some(acc);
        base_input = base_input.map(|text| text.trim().to_string());
        return finish_package(
            &base_input.unwrap_or_default(),
            package_materials,
            materials_after,
            depth,
        );
    };

    if base_text.is_empty() {
        return Err(Error::InvalidHash {
            detail: format!("Unparseable package base: {input}"),
        });
    }
    finish_package(&base_text, package_materials, materials_after, depth)
}

fn finish_package(
    base_text: &str,
    package_materials: Option<String>,
    materials_after: bool,
    depth: u32,
) -> Result<CsaIdentifier> {
    let base = parse_csa(base_text, depth + 1)?;
    let mut result = CsaIdentifier::empty(CsaKind::Package);
    result.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
    if let Some(materials) = package_materials {
        if !materials.is_empty() {
            result.package_materials = Some(materials);
        }
    }
    result.package_keyword = Some("PACKAGE".to_string());
    result.materials_after_keyword = materials_after;
    Ok(result)
}

/// `Identifier.try_parse`: the package base scan wants a `None`, not a
/// raise.
fn try_parse(input: &str, depth: u32) -> Option<CsaIdentifier> {
    parse_csa(input, depth + 1).ok()
}

/// `Pubid::Csa::Parser.normalize_input` + `inject_publisher_prefix` + the
/// artifact: the bound map the builder reads.
fn parse_tree(normalized: &str) -> Result<Tree> {
    let normalized = normalize_input(normalized)?;
    let prefix = publisher_prefix_for(&normalized);
    let artifact = csa_artifact()?;
    let bound = artifact.parse_and_bind(ENTRY, &normalized)?;
    let mut tree = bound_tree(&bound);
    if let Some(prefix) = prefix {
        inject_publisher_prefix(&mut tree, prefix);
    }
    Ok(tree)
}

/// `Pubid::Csa::Parser.__normalize_input`: the `CONSOLIDATED` marker goes,
/// the `(Rnnnn)` spacing is repaired, the national prefixes become `CSA`,
/// and the whitespace collapses.
fn normalize_input(input: &str) -> Result<String> {
    if input.trim_start().starts_with('#') {
        return Err(Error::InvalidHash {
            detail: "Comment line".to_string(),
        });
    }
    let mut normalized = consolidated_paren_re().replace_all(input, " ").into_owned();
    normalized = consolidated_re().replace_all(&normalized, " ").into_owned();
    normalized = tight_reaffirmation_re()
        .replace_all(&normalized, "$1 (R$2)")
        .into_owned();
    normalized = normalized.replace("CEI/IEC", "IEC");
    normalized = cei_re().replace_all(&normalized, "IEC").into_owned();
    normalized = normalized
        .replace("CAN/CSA-", "CSA ")
        .replace("CAN3-", "CSA ");
    Ok(collapse_spaces(&normalized))
}

/// `Pubid::Csa::Parser.publisher_prefix_for`, read off the normalized
/// string.
fn publisher_prefix_for(normalized: &str) -> Option<&'static str> {
    if normalized.starts_with("CAN/CSA-") {
        Some("CAN/CSA-")
    } else if normalized.starts_with("CAN3-") {
        Some("CAN3-")
    } else if normalized.starts_with("CSA ") {
        Some("CSA")
    } else {
        None
    }
}

/// `Pubid::Csa::Parser.inject_publisher_prefix`: a combined or bundled part
/// group takes the prefix per position — the first part always, the later
/// ones only when they spelled a publisher of their own (or the comma form
/// repeats it) — and a plain hash takes it at the top level.
fn inject_publisher_prefix(tree: &mut Tree, prefix: &'static str) {
    let comma = tree.contains_key("comma_separator");
    if let Some(Value::Array(parts)) = tree.get_mut("csa_code_part") {
        for (index, part) in parts.iter_mut().enumerate() {
            if index > 0 && !comma {
                let Value::Object(part) = part else {
                    continue;
                };
                if !part.contains_key("part_has_publisher") {
                    continue;
                }
            }
            if let Value::Object(part) = part {
                part.insert("publisher_prefix".to_string(), prefix.into());
            }
        }
        return;
    }
    tree.insert("publisher_prefix".to_string(), prefix.into());
}

/// `Identifier.set_publisher_prefix`: the national prefix reaches the
/// container's members too.
fn set_publisher_prefix(id: &mut CsaIdentifier, prefix: &str) {
    if id.kind.is_single() || id.kind == CsaKind::CsaAdopted {
        id.publisher_prefix = Some(prefix.to_string());
    }
    if id.kind == CsaKind::Combined {
        for (index, part) in id.identifiers.iter_mut().enumerate() {
            if index > 0 && part.has_publisher != Some(true) {
                continue;
            }
            part.publisher_prefix = Some(prefix.to_string());
        }
    }
    if id.kind == CsaKind::Bundled {
        if let Some(CsaBase::Csa(base)) = id.base.as_deref_mut() {
            set_publisher_prefix(base, prefix);
        }
    }
}

/// The `(Rnnnn)` peel off a wrapped input: the four-digit year it stores,
/// whether it was spelled in four digits, and the input without it.
fn extract_reaffirmation(input: &str) -> (Option<String>, bool, String) {
    let Some(caps) = reaffirmation_re().captures(input) else {
        return (None, false, input.to_string());
    };
    let spelled = &caps[1];
    let was_4digit = spelled.len() == 4;
    // The reference widens only the two-digit spelling to a four-digit year
    // (`if reaffirm_year.length == 2`); a three-digit capture (a mutant the
    // grammar accepts through the `\d{2,4}` peel) is kept verbatim.
    let year = if spelled.len() == 2 {
        if spelled.parse::<u32>().unwrap_or(99) < 50 {
            format!("20{spelled}")
        } else {
            format!("19{spelled}")
        }
    } else {
        spelled.to_string()
    };
    let rest = reaffirmation_strip_re().replace(input, "").into_owned();
    (Some(year), was_4digit, rest)
}

/// The four-digit `(Rnnnn)` of a bundle or combined wrapper.
fn four_digit_reaffirmation(input: &str) -> Option<String> {
    reaffirmation_4digit_re()
        .captures(input)
        .map(|caps| caps[1].to_string())
}

/// `Identifier.parse_external_standard`: the ISO / IEC flavor that owns the
/// adopted international document.
fn parse_external_standard(input: &str) -> Option<crate::conformance::Identifier> {
    if iso_head_re().is_match(input) {
        let normalized = input.replacen("CEI/IEC", "IEC", 1);
        return try_foreign("iso", &normalized);
    }
    // The catalogue also prints the IWA designation without the ISO keyword
    // (`CAN/CSA-IWA 18:17` beside `CAN/CSA-ISO IWA 18:17`); the ISO parser
    // wants the `ISO/` prefix.
    if let Some(rest) = input.strip_prefix("IWA ") {
        return try_foreign("iso", &format!("ISO/IWA {rest}"));
    }
    if input.starts_with("CISPR ") {
        return try_foreign("iec", input);
    }
    None
}

/// The foreign parse the reference calls `Pubid::{Iso,Iec}.parse`.
fn try_foreign(flavor: &str, raw: &str) -> Option<crate::conformance::Identifier> {
    match flavor {
        "iso" => Some(crate::conformance::Identifier::Iso(
            crate::iso::IsoIdentifier::parse(raw).ok()?,
        )),
        "iec" => Some(crate::conformance::Identifier::Iec(
            crate::iec::IecIdentifier::parse(raw).ok()?,
        )),
        _ => None,
    }
}

/// The `/A1:22` → `/Amd 1:2022` repair the international adoption performs
/// before handing the string to the external parser.
fn expand_amendments(input: &str) -> String {
    amendment_slash_re()
        .replace_all(input, |caps: &regex::Captures| {
            let number = &caps[1];
            let separator = &caps[2];
            let year = &caps[3];
            let full = if year.len() == 2 {
                if year.parse::<u32>().unwrap_or(99) < 50 {
                    format!("20{year}")
                } else {
                    format!("19{year}")
                }
            } else {
                year.to_string()
            };
            format!("/Amd {number}{separator}{full}")
        })
        .into_owned()
}

/// The whitespace collapse every pre-parse path ends with.
fn collapse_spaces(input: &str) -> String {
    spaces_re().replace_all(input, " ").trim().to_string()
}

// ---------------------------------------------------------------------------
// The builder (`Pubid::Csa::Builder`)
// ---------------------------------------------------------------------------

/// A normalized bound map: the span-wrapped capture leaves scalarized and
/// the null-valued members dropped.
type Tree = Map<String, Value>;

/// `Builder#build`: the class dispatch, in the reference's order.
fn build_tree(tree: Tree) -> Result<CsaIdentifier> {
    let prefix = tree.get("publisher_prefix").and_then(capture_str);
    if matches!(prefix, Some("CAN/CSA-") | Some("CAN3-")) {
        return build_canadian_adopted(&tree);
    }
    if tree.contains_key("adoption_number") {
        return build_adoption(&tree);
    }
    if tree.contains_key("series_type") {
        return Ok(build_series(&tree));
    }
    if tree.contains_key("cec_part") {
        return Ok(build_cec(&tree));
    }
    if tree.contains_key("package_portion") {
        return build_package_tree(&tree);
    }
    if tree.contains_key("plus_separator") {
        return Ok(build_bundled(&tree));
    }
    if tree.contains_key("csa_code_part") {
        return Ok(build_combined(&tree));
    }
    build_single(&tree, None)
}

/// `Builder#build_single`: one single-document identifier off a capture map.
fn build_single(data: &Tree, klass: Option<CsaKind>) -> Result<CsaIdentifier> {
    let kind = klass.unwrap_or_else(|| select_single_class(data));
    let mut id = CsaIdentifier::empty(kind);

    if let Some(prefix) = data.get("publisher_prefix").and_then(capture_str) {
        id.publisher_prefix = Some(prefix.to_string());
    } else if data.contains_key("code") {
        id.code_only = true;
    }
    if data.contains_key("has_publisher") {
        id.has_publisher = Some(true);
    }

    // The code, with the dash-year extraction when the grammar spelled the
    // year inside the code. A Cec keeps its code on `cec_part` instead.
    if let Some(code) = data.get("code").and_then(capture_str) {
        if kind != CsaKind::Cec {
            let extracted = if !data.contains_key("year") {
                dash_year_code_re().captures(code)
            } else {
                None
            };
            match extracted {
                Some(caps) => {
                    id.number = Some(caps[1].to_string());
                    id.year = Some(format!("20{}", &caps[2]));
                    id.year_format = Some("dash".to_string());
                }
                None => id.number = Some(code.to_string()),
            }
        }
    }
    if kind == CsaKind::Cec {
        if let (Some(code), true) = (
            data.get("code").and_then(capture_str),
            id.cec_part.is_none(),
        ) {
            id.cec_part = Some(code.to_string());
        }
        if let Some(no_number) = data.get("no_number").and_then(capture_str) {
            id.no_number = Some(no_number.to_string());
        }
        id.number = cec_number(id.cec_part.as_deref(), id.no_number.as_deref());
    }

    if let Some(series_prefix) = data.get("series_prefix").and_then(capture_str) {
        id.series_prefix = Some(series_prefix.to_string());
    }
    if data.contains_key("series") {
        id.series = Some(true);
    }

    let year_format = if data.contains_key("dash_format") {
        "dash"
    } else {
        "colon"
    };
    if let (Some(year), true) = (data.get("year").and_then(capture_str), id.year.is_none()) {
        let year_prefix = data.get("year_prefix").and_then(capture_str);
        id.year = Some(expand_year(year, year_prefix));
        if year.len() == 4 {
            id.original_year_4digit = true;
        }
        id.year_format = Some(year_format.to_string());
    }

    if let Some(prefix) = data.get("year_prefix").and_then(capture_str) {
        id.year_prefix = Some(prefix.to_string());
        if prefix == "F" {
            id.french = Some(true);
        }
    }
    if data.contains_key("french") {
        id.french = Some(true);
    }

    set_reaffirmation(&mut id, data);

    if let Some(package) = data.get("package_portion").and_then(capture_str) {
        id.package = Some(package.to_string());
    }
    Ok(id)
}

/// `Builder#select_identifier_class`: the mutually exclusive dispatch onto
/// the single-document classes.
fn select_single_class(data: &Tree) -> CsaKind {
    if data.contains_key("no_notation") && data.contains_key("no_number") {
        return CsaKind::Cec;
    }
    if data.contains_key("series_type") {
        return CsaKind::Series;
    }
    if let Some(series) = data.get("series").and_then(capture_str) {
        if series == "SERIES" {
            return CsaKind::Series;
        }
    }
    CsaKind::Standard
}

/// The two-digit year expands to four (`00`–`49` → `20xx`, `50`–`99` →
/// `19xx`), and an `M` prefix always means the 1900s.
fn expand_year(year: &str, year_prefix: Option<&str>) -> String {
    if year.len() != 2 {
        return year.to_string();
    }
    if year_prefix == Some("M") {
        return format!("19{year}");
    }
    if year.parse::<u32>().unwrap_or(99) < 50 {
        format!("20{year}")
    } else {
        format!("19{year}")
    }
}

/// The reaffirmation capture pair: a spelled-four-digit year is stored as-is
/// and remembered, a spelled-two-digit one is expanded.
fn set_reaffirmation(id: &mut CsaIdentifier, data: &Tree) {
    if let Some(four) = data.get("reaffirmation_4digit").and_then(capture_str) {
        id.reaffirmation = Some(four.to_string());
        id.original_reaffirmation_4digit = true;
    } else if let Some(two) = data.get("reaffirmation_2digit").and_then(capture_str) {
        id.reaffirmation = Some(expand_year(two, None));
        id.original_reaffirmation_4digit = false;
    } else if let Some(raw) = data.get("reaffirmation") {
        id.reaffirmation = Some(match raw {
            Value::Object(fields) => fields
                .get("year")
                .and_then(capture_str)
                .unwrap_or_default()
                .to_string(),
            other => capture_str(other).unwrap_or_default().to_string(),
        });
    }
}

/// `Builder#build_series`: the SERIES designation is the document type, so
/// it carries no `has_publisher` and always sets `series`.
fn build_series(data: &Tree) -> CsaIdentifier {
    let mut series = CsaIdentifier::empty(CsaKind::Series);
    series.series = Some(true);
    if let Some(prefix) = data.get("publisher_prefix").and_then(capture_str) {
        series.publisher_prefix = Some(prefix.to_string());
    }
    if let Some(series_prefix) = data.get("series_prefix").and_then(capture_str) {
        series.series_prefix = Some(series_prefix.to_string());
    }
    if let Some(code) = data.get("code").and_then(capture_str) {
        series.number = Some(code.to_string());
    }
    if let Some(year) = data.get("year").and_then(capture_str) {
        series.year = Some(expand_year(
            year,
            data.get("year_prefix").and_then(capture_str),
        ));
        if year.len() == 4 {
            series.original_year_4digit = true;
        }
        series.year_format = Some(
            if data.contains_key("dash_format") {
                "dash"
            } else {
                "colon"
            }
            .to_string(),
        );
    }
    if let Some(prefix) = data.get("year_prefix").and_then(capture_str) {
        series.year_prefix = Some(prefix.to_string());
    }
    set_reaffirmation(&mut series, data);
    series
}

/// `Builder#build_cec`: the Canadian Electrical Code leaf.
fn build_cec(data: &Tree) -> CsaIdentifier {
    let mut cec = CsaIdentifier::empty(CsaKind::Cec);
    if let Some(prefix) = data.get("publisher_prefix").and_then(capture_str) {
        cec.publisher_prefix = Some(prefix.to_string());
    }
    if let Some(cec_part) = data.get("cec_part").and_then(capture_str) {
        cec.cec_part = Some(cec_part.to_string());
    }
    if let Some(no_number) = data.get("no_number").and_then(capture_str) {
        cec.no_number = Some(no_number.to_string());
    }
    cec.number = cec_number(cec.cec_part.as_deref(), cec.no_number.as_deref());
    if let Some(year) = data.get("year").and_then(capture_str) {
        cec.year = Some(expand_year(
            year,
            data.get("year_prefix").and_then(capture_str),
        ));
        if year.len() == 4 {
            cec.original_year_4digit = true;
        }
        cec.year_format = Some(
            if data.contains_key("dash_format") {
                "dash"
            } else {
                "colon"
            }
            .to_string(),
        );
    }
    if let Some(prefix) = data.get("year_prefix").and_then(capture_str) {
        cec.year_prefix = Some(prefix.to_string());
        if prefix == "F" {
            cec.french = Some(true);
        }
    }
    if data.contains_key("french") {
        cec.french = Some(true);
    }
    set_reaffirmation(&mut cec, data);
    cec
}

/// `Builder#build_canadian_adopted`: the artifact-level wrapper, built when
/// the grammar itself matched a national prefix.
fn build_canadian_adopted(data: &Tree) -> Result<CsaIdentifier> {
    let original_prefix = data.get("publisher_prefix").and_then(capture_str);
    let mut wrapped = data.clone();
    wrapped.remove("publisher_prefix");
    let mut base = if wrapped.contains_key("series_type") {
        build_series(&wrapped)
    } else if wrapped.contains_key("cec_part") {
        build_cec(&wrapped)
    } else {
        build_single(&wrapped, None)?
    };
    if let Some(prefix) = original_prefix {
        base.publisher_prefix = Some(prefix.to_string());
    }
    let mut canadian_adopted = CsaIdentifier::empty(CsaKind::CanadianAdopted);
    canadian_adopted.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
    if let Some(four) = data.get("reaffirmation_4digit").and_then(capture_str) {
        canadian_adopted.reaffirmation = Some(four.to_string());
    } else if let Some(two) = data.get("reaffirmation_2digit").and_then(capture_str) {
        canadian_adopted.reaffirmation = Some(expand_year(two, None));
    } else if let Some(raw) = data.get("reaffirmation") {
        canadian_adopted.reaffirmation = Some(match raw {
            Value::Object(fields) => fields
                .get("year")
                .and_then(capture_str)
                .unwrap_or_default()
                .to_string(),
            other => capture_str(other).unwrap_or_default().to_string(),
        });
    }
    Ok(canadian_adopted)
}

/// `Builder#build_adoption`: the international adoption the grammar matched
/// (`adoption_*` captures).
fn build_adoption(data: &Tree) -> Result<CsaIdentifier> {
    let text = |key: &str| data.get(key).and_then(capture_str).unwrap_or_default();
    let mut adoption_org = text("adoption_org").to_string();
    let adoption_number = text("adoption_number");
    let adoption_year = text("adoption_year");
    if let Some(iso_type) = data.get("iso_type").and_then(capture_str) {
        adoption_org = format!("{adoption_org} {iso_type}");
    }
    let year_sep = data
        .get("adoption_year_sep")
        .and_then(capture_str)
        .unwrap_or(":");
    let wrapped_year = if adoption_year.len() == 2 {
        format!("20{adoption_year}")
    } else {
        adoption_year.to_string()
    };
    let base_text = format!("{adoption_org} {adoption_number}{year_sep}{wrapped_year}");
    let base = if data.contains_key("adoption_amendment") {
        let amendment_year = text("adoption_amendment_year");
        let wrapped_amendment_year = if amendment_year.len() == 2 {
            format!("20{amendment_year}")
        } else {
            amendment_year.to_string()
        };
        let amendment_text = format!(
            "{base_text}/Amd {}:{wrapped_amendment_year}",
            text("adoption_amendment")
        );
        parse_adoption_base(&adoption_org, &amendment_text)
    } else {
        let wrapped_id = if adoption_org == "CEI/IEC" {
            base_text.replace("CEI/IEC", "IEC")
        } else {
            base_text.clone()
        };
        parse_adoption_base(&adoption_org, &wrapped_id)
    }
    .ok_or_else(|| Error::InvalidHash {
        detail: format!("Unparseable adopted standard: {base_text}"),
    })?;
    let mut adoption = CsaIdentifier::empty(CsaKind::CsaAdopted);
    adoption.base = Some(Box::new(CsaBase::Foreign(Box::new(base))));
    if let Some(raw) = data.get("reaffirmation") {
        adoption.reaffirmation = Some(match raw {
            Value::Object(fields) => fields
                .get("year")
                .and_then(capture_str)
                .unwrap_or_default()
                .to_string(),
            other => capture_str(other).unwrap_or_default().to_string(),
        });
    }
    Ok(adoption)
}

/// `Builder#build_adoption`'s flavor choice: ISO or CEI heads go to the ISO
/// flavor, an IEC head to the IEC flavor, anything else tries ISO then IEC.
fn parse_adoption_base(adoption_org: &str, text: &str) -> Option<crate::conformance::Identifier> {
    if adoption_org.starts_with("ISO") || adoption_org.starts_with("CEI") {
        return try_foreign("iso", text);
    }
    if adoption_org.starts_with("IEC") {
        return try_foreign("iec", text);
    }
    try_foreign("iso", text).or_else(|| try_foreign("iec", text))
}

/// `Builder#strip_part_prefix`: the combined / bundled part group's `part_`
/// prefix comes off, leaving the plain field names.
fn strip_part_prefix(part: &Value) -> Tree {
    let mut out = Tree::new();
    if let Value::Object(fields) = part {
        for (key, value) in fields {
            let name = key.strip_prefix("part_").unwrap_or(key);
            out.insert(name.to_string(), value.clone());
        }
    }
    out
}

/// The `csa_code_part[]` group as a capture-map list.
fn part_array(data: &Tree) -> Vec<Tree> {
    match data.get("csa_code_part") {
        Some(Value::Array(parts)) => parts.iter().map(strip_part_prefix).collect(),
        _ => Vec::new(),
    }
}

/// `Builder#build_bundled`: the base plus the amendments bundled with it.
fn build_bundled(data: &Tree) -> CsaIdentifier {
    let parts = part_array(data);
    let mut bundled = CsaIdentifier::empty(CsaKind::Bundled);
    if let Some(first) = parts.first() {
        if let Ok(base) = build_single(first, None) {
            bundled.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
        }
    }
    bundled.bundled_with = parts[1..]
        .iter()
        .filter_map(|part| build_single(part, None).ok())
        .collect();
    if let Some(four) = data.get("reaffirmation_4digit").and_then(capture_str) {
        bundled.reaffirmation = Some(four.to_string());
        bundled.original_reaffirmation_4digit = true;
    } else if let Some(two) = data.get("reaffirmation_2digit").and_then(capture_str) {
        bundled.reaffirmation = Some(expand_year(two, None));
    } else if let Some(raw) = data.get("reaffirmation") {
        bundled.reaffirmation = Some(capture_str(raw).unwrap_or_default().to_string());
    }
    bundled
}

/// `Builder#build_combined`: the co-equal designations, the separator and
/// the optional package portion.
fn build_combined(data: &Tree) -> CsaIdentifier {
    let mut parts = part_array(data);
    // SERIES and series_prefix bind as top-level scalars: the capture only
    // fires in the parts that carry the keyword, and array bindings pair
    // occurrences by index, so a sparse capture would land on the wrong
    // part. The keyword qualifies the designation it follows — the last
    // part in every combined form.
    if let Some(series) = data.get("part_series") {
        if let Some(last) = parts.last_mut() {
            // The part group's `part_` prefix is already stripped here, so
            // the hoisted keys land under their plain names.
            last.insert("series".to_string(), series.clone());
            if let Some(series_prefix) = data.get("part_series_prefix") {
                last.insert("series_prefix".to_string(), series_prefix.clone());
            }
        }
    }
    let mut combined = CsaIdentifier::empty(CsaKind::Combined);
    combined.identifiers = parts
        .iter()
        .filter_map(|part| build_single(part, None).ok())
        .collect();
    combined.separator = if data.contains_key("comma_separator") {
        ", ".to_string()
    } else {
        "/".to_string()
    };
    if let Some(four) = data.get("reaffirmation_4digit").and_then(capture_str) {
        combined.reaffirmation = Some(four.to_string());
        combined.original_reaffirmation_4digit = true;
    } else if let Some(two) = data.get("reaffirmation_2digit").and_then(capture_str) {
        combined.reaffirmation = Some(expand_year(two, None));
    } else if let Some(raw) = data.get("reaffirmation") {
        combined.reaffirmation = Some(capture_str(raw).unwrap_or_default().to_string());
    }
    if let Some(package) = data.get("package_portion").and_then(capture_str) {
        combined.package = Some(package.to_string());
    }
    combined
}

/// `Builder#build_package`: the artifact-level package, built when the
/// grammar matched a `package_portion` on a single identifier.
fn build_package_tree(data: &Tree) -> Result<CsaIdentifier> {
    let mut base_data = data.clone();
    let portion = base_data.remove("package_portion");
    let base = build_single(&base_data, None)?;
    let mut package = CsaIdentifier::empty(CsaKind::Package);
    package.base = Some(Box::new(CsaBase::Csa(Box::new(base))));
    if let Some(portion) = portion.and_then(|value| capture_str(&value).map(str::to_string)) {
        package.package_materials = Some(portion);
    }
    Ok(package)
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

// ---------------------------------------------------------------------------
// The pre-parse regexes
// ---------------------------------------------------------------------------

fn non_standard_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        crate::regex_cache::cached_regex(r"^CSA (Communities|Group|Learning|OnDemand|Update)")
    })
}
fn cei_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\bCEI\b"))
}
fn spaced_csa_dash_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\s+CSA-"))
}
fn dash_year_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"-\d{2}\b"))
}
fn international_adoption_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        crate::regex_cache::cached_regex(r"^CSA (ISO/IEC|CEI/IEC|CISPR|IEC|CEI|ISO|IWA)\s(.*)$")
    })
}
fn short_year_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r":(\d{2})\b"))
}
fn amendment_slash_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"/A(\d+)([:/-])(\d{2,4})\b"))
}
fn package_keyword_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i)\sPACKAGE\b"))
}
fn package_after_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i)\s+PACKAGE\s+"))
}
fn package_year_then_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i):(\d{2,4})(\s+[^P]+)\s+PACKAGE"))
}
fn year_token_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r":\d{2,4}"))
}
fn combined_comma_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r",\s+CSA"))
}
fn package_combined_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i)^(.+?)(\s+&[^P]+)\s+PACKAGE$"))
}
fn package_trailing_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i)^(.*?)\s+PACKAGE\s*$"))
}
fn trailing_package() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(?i)\sPACKAGE\s*$"))
}
fn consolidated_paren_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\s*\(\s*CONSOLIDATED\s*\)\s*"))
}
fn consolidated_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\s*\bCONSOLIDATED\b\s*"))
}
fn tight_reaffirmation_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"(\S)\(R(\d{2,4})\)"))
}
fn reaffirmation_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\(R(\d{2,4})\)"))
}
fn reaffirmation_4digit_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\(R(\d{4})\)"))
}
/// The `(Rnnnn)` peel, the space before it included (the reference's
/// `sub(/\s*\(R\d{2,4}\)/, "")`).
fn reaffirmation_strip_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\s*\(R\d{2,4}\)"))
}
fn iso_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"^(ISO/IEC|ISO|IEC|CEI|CEI/IEC)\s"))
}
fn amendment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"/Amd\s+(\d+)([:/-])(\d{2,4})\b"))
}
fn dash_year_code_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"^(.+)-(\d{2})$"))
}
fn spaces_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| crate::regex_cache::cached_regex(r"\s+"))
}

#[cfg(test)]
mod tests {
    use super::{CsaIdentifier, CsaKind};
    use serde_json::json;

    fn parse(input: &str) -> CsaIdentifier {
        CsaIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_single_document_faces() {
        let dated = parse("CSA B149.1:20");
        assert_eq!(dated.kind, CsaKind::Standard);
        assert_eq!(dated.number.as_deref(), Some("B149.1"));
        assert_eq!(dated.year.as_deref(), Some("2020"));
        assert_eq!(dated.year_format.as_deref(), Some("colon"));
        assert_eq!(
            dated.to_hash(),
            json!({
                "_type": "pubid:csa:standard",
                "number": "B149.1",
                "year": "2020",
                "year_format": "colon",
                "has_publisher": true,
                "publisher_prefix": "CSA",
            })
        );
        assert_eq!(dated.to_human(), "CSA B149.1:20");
        assert_eq!(dated.to_urn().as_deref(), Some("urn:csa:csa:B149.1:20"));

        // The dash face, the reaffirmation and the four-digit spelling.
        let dash = parse("CSA C22.1-15 (R2023)");
        assert_eq!(dash.year_format.as_deref(), Some("dash"));
        assert_eq!(dash.reaffirmation.as_deref(), Some("2023"));
        assert!(dash.original_reaffirmation_4digit);
        assert!(!dash.original_year_4digit);
        assert_eq!(dash.to_human(), "CSA C22.1-15 (R2023)");
        assert_eq!(parse("CSA C22.1-2015").to_human(), "CSA C22.1-2015");

        // The code-only face prints no publisher and keeps an empty URN
        // segment.
        let bare = parse("B651HB-18");
        assert!(bare.code_only);
        assert_eq!(bare.to_human(), "B651HB-18");
        assert_eq!(
            bare.to_urn().as_deref(),
            Some("urn:csa::B651HB:18:format.dash")
        );

        // The French and metric editions.
        let french = parse("CSA B149.1:F20");
        assert_eq!(french.year_prefix.as_deref(), Some("F"));
        assert_eq!(french.french, Some(true));
        assert_eq!(french.to_human(), "CSA B149.1:F20");
        assert_eq!(
            french.to_urn().as_deref(),
            Some("urn:csa:csa:B149.1:F20:french")
        );
        let metric = parse("CSA C22.2 NO. 125-M84 (R2004)");
        assert_eq!(metric.year.as_deref(), Some("1984"));
        assert_eq!(metric.to_human(), "CSA C22.2 NO. 125-M84 (R2004)");
    }

    #[test]
    fn the_series_and_the_electrical_code() {
        let series = parse("CSA A165 SERIES:14 (R2024)");
        assert_eq!(series.kind, CsaKind::Series);
        assert_eq!(series.series, Some(true));
        assert_eq!(series.has_publisher, None);
        assert_eq!(
            series.to_urn().as_deref(),
            Some("urn:csa:csa:A165:series.true:14:reaff.2024")
        );
        assert_eq!(series.to_human(), "CSA A165 SERIES:14 (R2024)");
        assert_eq!(
            parse("CSA Z240 MH SERIES:16 (R2025)").to_human(),
            "CSA Z240 MH SERIES:16 (R2025)"
        );

        let cec = parse("CSA C22.2 NO. 286:23");
        assert_eq!(cec.kind, CsaKind::Cec);
        assert_eq!(cec.cec_part.as_deref(), Some("C22.2"));
        assert_eq!(cec.no_number.as_deref(), Some("286"));
        assert_eq!(cec.number.as_deref(), Some("C22.2-286"));
        assert_eq!(cec.has_publisher, None);
        assert_eq!(
            cec.to_hash(),
            json!({
                "_type": "pubid:csa:cec",
                "number": "C22.2-286",
                "no_number": "286",
                "year": "2023",
                "year_format": "colon",
                "publisher_prefix": "CSA",
                "cec_part": "C22.2",
            })
        );
        assert_eq!(cec.to_human(), "CSA C22.2 NO. 286:23");
        assert_eq!(
            cec.to_urn().as_deref(),
            Some("urn:csa:csa:C22.2-286:no.286:23")
        );
    }

    #[test]
    fn the_national_adoption_wrapper() {
        let plain = parse("CAN/CSA-Z662:23 (R2024)");
        assert_eq!(plain.kind, CsaKind::CanadianAdopted);
        let base = plain.base.as_deref().expect("base");
        assert_eq!(base.to_human(), "CSA-Z662:23 (R2024)");
        assert_eq!(plain.to_human(), "CAN/CSA-Z662:23 (R2024)");

        // A dash-spelled reaffirmation takes a space after a two-digit year.
        assert_eq!(
            parse("CAN/CSA-A123.2-03 (R2023)").to_human(),
            "CAN/CSA-A123.2-03 (R2023)"
        );
        // The historical CAN3- prefix is complete on its own.
        assert_eq!(
            parse("CAN3-A451.1-M86 (R2001)").to_human(),
            "CAN3-A451.1-M86 (R2001)"
        );
        assert_eq!(
            parse("CAN3-Z299.0-86 (R2006)").to_human(),
            "CAN3-Z299.0-86 (R2006)"
        );
        // A SERIES designation keeps the full national prefix.
        let series = parse("CAN/CSA-A220 SERIES-06 (R2021)");
        assert_eq!(
            series
                .base
                .as_deref()
                .and_then(|base| base.as_csa())
                .map(|id| id.kind),
            Some(CsaKind::Series)
        );
        assert_eq!(series.to_human(), "CAN/CSA-A220 SERIES-06 (R2021)");
    }

    #[test]
    fn the_international_adoption_wrapper() {
        let adopted = parse("CSA ISO/IEC 8824-1:22");
        assert_eq!(adopted.kind, CsaKind::CsaAdopted);
        assert_eq!(adopted.to_human(), "CSA ISO/IEC 8824-1:22");
        assert_eq!(
            adopted.to_hash()["base"],
            json!({
                "_type": "pubid:iso:international-standard",
                "number": "8824",
                "part": "1",
                "year": "2022",
                "copublishers": ["IEC"],
            })
        );
        assert_eq!(adopted.to_urn(), None);
        // The IWA designation without its ISO keyword.
        let iwa = parse("CSA IWA 18:17");
        assert_eq!(iwa.to_human(), "CSA IWA 18:17");
        assert_eq!(
            iwa.to_hash()["base"]["_type"],
            json!("pubid:iso:international-workshop-agreement")
        );
        // A technical report with its reaffirmation.
        let tr = parse("CSA ISO/IEC TR 12785-3:15 (R2019)");
        assert_eq!(tr.to_human(), "CSA ISO/IEC TR 12785-3:15 (R2019)");
        assert_eq!(
            tr.to_hash()["base"]["_type"],
            json!("pubid:iso:technical-report")
        );
    }

    #[test]
    fn the_bundles_the_combinations_and_the_packages() {
        let bundle = parse("CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21 (R2021)");
        assert_eq!(bundle.kind, CsaKind::Bundled);
        assert_eq!(bundle.bundled_with.len(), 2);
        assert_eq!(
            bundle.to_human(),
            "CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21 (R2021)"
        );
        assert_eq!(bundle.to_urn(), None);
        // The NO. spelling of the same bundle is a normalizing alias.
        assert_eq!(
            parse("CAN/CSA C22.2 NO. 60601-1-6:11 + A1:15 + A2:21 (R2021)").to_human(),
            "CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21 (R2021)"
        );

        let slash = parse("CSA A23.1:24/CSA A23.2:24");
        assert_eq!(slash.kind, CsaKind::Combined);
        assert_eq!(slash.separator, "/");
        assert_eq!(slash.to_human(), "CSA A23.1:24/CSA A23.2:24");
        assert_eq!(
            parse("CSA N285.0:23/CSA N285.6 SERIES:23").to_human(),
            "CSA N285.0:23/CSA N285.6 SERIES:23"
        );
        assert_eq!(
            parse("CAN/CSA-B138.1-17/CAN/CSA-B138.2-17 (R2022)").to_human(),
            "CAN/CSA-B138.1-17/CAN/CSA-B138.2-17 (R2022)"
        );

        let package = parse("CSA B108:23 PACKAGE");
        assert_eq!(package.kind, CsaKind::Package);
        assert_eq!(package.to_human(), "CSA B108:23 PACKAGE");
        assert_eq!(
            parse("CSA Z662:23 PACKAGE INCLUDES: +1 (PDF & ESA)").to_human(),
            "CSA Z662:23 PACKAGE INCLUDES: +1 (PDF & ESA)"
        );
        assert_eq!(
            parse("CSA B137:23 SERIES A PACKAGE").to_human(),
            "CSA B137:23 SERIES A PACKAGE"
        );
        assert_eq!(
            parse("CSA B149.1:25, CSA B149.2:25 & Training Package").to_human(),
            "CSA B149.1:25, CSA B149.2:25 & Training Package"
        );
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "CSA B149.1:20",
            "CAN/CSA-C22.2 NO. 60601-1-1-02 (R011)",
            "CSA B149.1:F20",
            "B651HB-18",
            "CSA A165 SERIES:14 (R2024)",
            "CSA C22.2 NO. 286:23",
            "CSA C22.2 NO. 1-04 (R2009)",
            "CAN/CSA-Z662:23 (R2024)",
            "CAN3-Z299.0-86 (R2006)",
            "CAN/CSA-A220 SERIES-06 (R2021)",
            "CSA ISO/IEC 8824-1:22",
            "CSA IWA 18:17",
            "CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21 (R2021)",
            "CSA A23.1:24/CSA A23.2:24",
            "CSA A123.1-05/A123.5-05 (R2015)",
            "CSA N285.0:23/CSA N285.6 SERIES:23",
            "CSA B108:23 PACKAGE",
            "CSA B137:23 SERIES A PACKAGE",
            "CSA B149.1:25, CSA B149.2:25 & Training Package",
        ] {
            let id = parse(input);
            let rebuilt = CsaIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in [
            "# a comment",
            "CSA Group Training",
            "nonsense",
            "IEC 60601-1:2005",
            "CSA C22.2 NO. 60079-18A:16 (R2021)",
        ] {
            assert!(
                CsaIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn the_catalogue_csa_asme_dual_routes_to_asme() {
        for (input, human) in [
            ("CSA B44.1-11/ASME A17.5:2011", "ASME A17.5/CSA B44.1-2011"),
            ("CSA B44.9:23/ASME A17.9-2023", "ASME A17.9/CSA B44.9-2023"),
        ] {
            let parsed = super::parse_entry(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(parsed.to_human(), human, "{input}");
            let hash = parsed.to_hash();
            assert!(hash["_type"]
                .as_str()
                .is_some_and(|t| t.starts_with("pubid:asme:")));
        }
    }
}
