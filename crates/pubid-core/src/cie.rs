//! The cie flavor: the International Commission on Illumination's
//! publications — the standards (`CIE 015:2018`, the `S`-prefixed
//! `CIE S 017/E:2011`, the `D`-series `CIE D001-2006`, the `DIS` draft
//! stage), the joint publications (`CIE ISO 10916:2024`, `CIE IEC 017.4-1987`),
//! the dual-published standards (`CIE S 009:2002/IEC 62471:2006`), the
//! identical-to-ISO documents (`CIE S 006.1/1998 (ISO 16508:1999)`), the
//! conference proceedings (`CIE x005-1992`), the proceedings papers
//! (`CIE OP02 1-5`, `CIE x043-OP01`), the tutorial bundles, the `-SPn`
//! supplements, the `/CorN` corrigenda and the comma-list bundles.
//!
//! CIE has no flat `key_value` block: the artifact binds the raw attribute
//! wire — `number` / `part` / `iteration` flat, `language` a nested
//! `{code, format[, translation_year]}` record, the date captures
//! (`current_date` / `legacy_date` / `date_then_lang` / `lang_before` /
//! `slash_year`) driving the `style` era, `s_prefix` / `d_prefix` the
//! boolean markers, and the `_type` tag naming the class.
//!
//! `style` is the sole number<->year separator field (`current` → `:`,
//! `legacy` → `-`, `slash` → `/`); it defaults to `current`, so the
//! canonical hash drops it for the majority of rows.
//!
//! The builder is `Pubid::Cie::Builder`: one attribute hash serves every
//! type and is then narrowed to the keys the chosen class declares (the
//! reference's constructor refuses an unknown key). The prose mirrors the
//! pubid-ts `cie` delta byte for byte.

use serde_json::{Map, Value};

use crate::artifact::cie_artifact;
use crate::bound::optional_hash_str;
use crate::error::{Error, Result};

/// The `_type` prefix every cie tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:cie:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The ten CIE document classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CieKind {
    /// A CIE standard (`CIE 015:2018`, `CIE S 017/E:2011`).
    Standard,
    /// A joint publication (`CIE ISO 10916:2024`, `CIE IEC 017.4-1987`).
    JointPublished,
    /// A dual-published standard (`CIE S 009:2002/IEC 62471:2006`).
    DualPublished,
    /// A document identical to an ISO standard (`CIE S 006.1/1998 (ISO …)`).
    Identical,
    /// A conference (`CIE x005-1992`).
    Conference,
    /// A proceedings paper (`CIE OP02 1-5`, `CIE x043-OP01`).
    Proceedings,
    /// A tutorial bundle (`CIE Tutorials Bundle 1`).
    TutorialBundle,
    /// A supplement (`CIE 121-SP1:2009`).
    Supplement,
    /// A corrigendum (`CIE 232:2019/Cor1:2020`, `CIE 249:2022-Cor1`).
    Corrigendum,
    /// A comma-list bundle (`CIE 198-SP1.1:2011,198-SP1.2:2011,…`).
    Bundle,
}

impl CieKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            CieKind::Standard => "pubid:cie:standard",
            CieKind::JointPublished => "pubid:cie:joint-published",
            CieKind::DualPublished => "pubid:cie:dual-published",
            CieKind::Identical => "pubid:cie:identical",
            CieKind::Conference => "pubid:cie:conference",
            CieKind::Proceedings => "pubid:cie:proceedings",
            CieKind::TutorialBundle => "pubid:cie:tutorial-bundle",
            CieKind::Supplement => "pubid:cie:supplement",
            CieKind::Corrigendum => "pubid:cie:corrigendum",
            CieKind::Bundle => "pubid:cie:bundle",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:cie:standard" => CieKind::Standard,
            "pubid:cie:joint-published" => CieKind::JointPublished,
            "pubid:cie:dual-published" => CieKind::DualPublished,
            "pubid:cie:identical" => CieKind::Identical,
            "pubid:cie:conference" => CieKind::Conference,
            "pubid:cie:proceedings" => CieKind::Proceedings,
            "pubid:cie:tutorial-bundle" => CieKind::TutorialBundle,
            "pubid:cie:supplement" => CieKind::Supplement,
            "pubid:cie:corrigendum" => CieKind::Corrigendum,
            "pubid:cie:bundle" => CieKind::Bundle,
            _ => return None,
        })
    }

    /// Whether the class carries a `code_string` (the four `CodeAttributes`
    /// classes: the standard, the joint / dual published and the identical).
    fn has_code(self) -> bool {
        matches!(
            self,
            CieKind::Standard
                | CieKind::JointPublished
                | CieKind::DualPublished
                | CieKind::Identical
        )
    }

    /// Whether the class declares `s_prefix` (Standard, DualPublished,
    /// Identical).
    fn has_s_prefix(self) -> bool {
        matches!(
            self,
            CieKind::Standard | CieKind::DualPublished | CieKind::Identical
        )
    }

    /// Whether the class declares `language`.
    fn has_language(self) -> bool {
        matches!(
            self,
            CieKind::Standard | CieKind::JointPublished | CieKind::Identical
        )
    }

    /// Whether the class declares `stage`.
    fn has_stage(self) -> bool {
        matches!(self, CieKind::Standard | CieKind::JointPublished)
    }
}

/// The CIE language component: a code and one of four printed formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CieLanguage {
    /// The language code (`E`, `F`, `DE`, …).
    pub code: Option<String>,
    /// The printed form (`slash`, `slash_colon`, `paren`, `paren_year`).
    pub format: Option<String>,
    /// The translation year of the `paren_year` form.
    pub translation_year: Option<String>,
}

impl CieLanguage {
    fn to_hash(&self) -> Value {
        let mut object = Map::new();
        if let Some(code) = &self.code {
            object.insert("code".into(), code.clone().into());
        }
        if let Some(format) = &self.format {
            object.insert("format".into(), format.clone().into());
        }
        if let Some(year) = &self.translation_year {
            object.insert("translation_year".into(), year.clone().into());
        }
        Value::Object(object)
    }

    fn render(&self) -> String {
        match self.format.as_deref() {
            Some("slash") | Some("slash_colon") => {
                format!("/{}", self.code.clone().unwrap_or_default())
            }
            Some("paren_year") => format!(
                " ({}-{})",
                self.code.clone().unwrap_or_default(),
                self.translation_year.clone().unwrap_or_default()
            ),
            _ => format!("({})", self.code.clone().unwrap_or_default()),
        }
    }
}

/// A CIE identifier — one of the ten classes.
#[derive(Debug, Clone, PartialEq)]
pub struct CieIdentifier {
    /// The class.
    pub kind: CieKind,
    /// The number<->year separator (and era): `current` (default), `legacy`
    /// or `slash`.
    pub style: String,
    /// The publication year.
    pub year: Option<String>,
    /// The document number (`018`, `170`, `11664`).
    pub number: Option<String>,
    /// The part (`1`, `4`).
    pub part: Option<String>,
    /// The iteration (`2` in `018.2`).
    pub iteration: Option<String>,
    /// The original part separator (`slash` or `dash`).
    pub part_separator: Option<String>,
    /// The `S` prefix flag.
    pub s_prefix: bool,
    /// The `D`-series prefix flag.
    pub d_prefix: bool,
    /// The language component.
    pub language: Option<CieLanguage>,
    /// The draft stage (`DIS`, `DS`).
    pub stage: Option<String>,
    /// The co-publisher (`ISO`, `IEC`, `ISO/CIE`).
    pub copublisher: Option<String>,
    /// The document type (`TR`).
    pub doc_type: Option<String>,
    /// The ISO reference of an identical document.
    pub iso_reference: Option<String>,
    /// The IEC portion of a dual-published document.
    pub iec_identifier: Option<String>,
    /// The conference amendment number.
    pub amendment_number: Option<String>,
    /// The opaque conference `/slug` variant.
    pub variant: Option<String>,
    /// The parent conference of a proceedings paper (the x-form).
    pub conference: Option<String>,
    /// The page range of a proceedings paper (the standalone form).
    pub page: Option<String>,
    /// The wrapped document (supplements, corrigenda, bundles).
    pub base: Option<Box<CieIdentifier>>,
    /// The bundle members.
    pub ids: Vec<CieIdentifier>,
}

impl CieIdentifier {
    /// An empty identifier of the given class.
    fn empty(kind: CieKind) -> Self {
        CieIdentifier {
            kind,
            style: "current".to_string(),
            year: None,
            number: None,
            part: None,
            iteration: None,
            part_separator: None,
            s_prefix: false,
            d_prefix: false,
            language: None,
            stage: None,
            copublisher: None,
            doc_type: None,
            iso_reference: None,
            iec_identifier: None,
            amendment_number: None,
            variant: None,
            conference: None,
            page: None,
            base: None,
            ids: Vec::new(),
        }
    }

    /// Parse an input spelling (`Pubid::Cie::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let normalized = preprocess(input);
        let artifact = cie_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, &normalized)?;
        let tree = bound_tree(&bound);
        build(&tree, input)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = CieKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not a cie class: {tag:?}"),
        })?;
        let mut id = Self::empty(kind);
        id.style = optional_hash_str(hash, "style")
            .unwrap_or("current")
            .to_string();
        id.year = optional_hash_str(hash, "year").map(str::to_string);
        id.number = optional_hash_str(hash, "number").map(str::to_string);
        id.part = optional_hash_str(hash, "part").map(str::to_string);
        id.iteration = optional_hash_str(hash, "iteration").map(str::to_string);
        id.part_separator = optional_hash_str(hash, "part_separator").map(str::to_string);
        id.s_prefix = hash.get("s_prefix").and_then(Value::as_bool) == Some(true);
        id.d_prefix = hash.get("d_prefix").and_then(Value::as_bool) == Some(true);
        id.language = match hash.get("language") {
            None | Some(Value::Null) => None,
            Some(language) => Some(CieLanguage {
                code: optional_hash_str(language, "code").map(str::to_string),
                format: optional_hash_str(language, "format").map(str::to_string),
                translation_year: optional_hash_str(language, "translation_year")
                    .map(str::to_string),
            }),
        };
        id.stage = optional_hash_str(hash, "stage").map(str::to_string);
        id.copublisher = optional_hash_str(hash, "copublisher").map(str::to_string);
        id.doc_type = optional_hash_str(hash, "doc_type").map(str::to_string);
        id.iso_reference = optional_hash_str(hash, "iso_reference").map(str::to_string);
        id.iec_identifier = optional_hash_str(hash, "iec_identifier").map(str::to_string);
        id.amendment_number = optional_hash_str(hash, "amendment_number").map(str::to_string);
        id.variant = optional_hash_str(hash, "variant").map(str::to_string);
        id.conference = optional_hash_str(hash, "conference").map(str::to_string);
        id.page = optional_hash_str(hash, "page").map(str::to_string);
        id.base = match hash.get("base") {
            None | Some(Value::Null) => None,
            Some(base) => Some(Box::new(Self::from_hash(base)?)),
        };
        id.ids = match hash.get("ids") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(Self::from_hash)
                .collect::<Result<Vec<_>>>()?,
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "ids is not an array".to_string(),
                })
            }
        };
        Ok(id)
    }

    /// The canonical hash: the class's declared attributes, with the
    /// defaults dropped (`style: current`, `s_prefix` / `d_prefix` false).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        if let Some(iteration) = &self.iteration {
            object.insert("iteration".into(), iteration.clone().into());
        }
        if let Some(separator) = &self.part_separator {
            object.insert("part_separator".into(), separator.clone().into());
        }
        if let Some(year) = &self.year {
            object.insert("year".into(), year.clone().into());
        }
        if self.style != "current" {
            object.insert("style".into(), self.style.clone().into());
        }
        if self.s_prefix {
            object.insert("s_prefix".into(), Value::Bool(true));
        }
        if self.d_prefix {
            object.insert("d_prefix".into(), Value::Bool(true));
        }
        if let Some(language) = &self.language {
            object.insert("language".into(), language.to_hash());
        }
        if let Some(stage) = &self.stage {
            object.insert("stage".into(), stage.clone().into());
        }
        if let Some(copublisher) = &self.copublisher {
            object.insert("copublisher".into(), copublisher.clone().into());
        }
        if let Some(doc_type) = &self.doc_type {
            object.insert("doc_type".into(), doc_type.clone().into());
        }
        if let Some(iso_reference) = &self.iso_reference {
            object.insert("iso_reference".into(), iso_reference.clone().into());
        }
        if let Some(iec_identifier) = &self.iec_identifier {
            object.insert("iec_identifier".into(), iec_identifier.clone().into());
        }
        if let Some(amendment_number) = &self.amendment_number {
            object.insert("amendment_number".into(), amendment_number.clone().into());
        }
        if let Some(variant) = &self.variant {
            object.insert("variant".into(), variant.clone().into());
        }
        if let Some(conference) = &self.conference {
            object.insert("conference".into(), conference.clone().into());
        }
        if let Some(page) = &self.page {
            object.insert("page".into(), page.clone().into());
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        if !self.ids.is_empty() {
            object.insert(
                "ids".into(),
                Value::Array(self.ids.iter().map(CieIdentifier::to_hash).collect()),
            );
        }
        Value::Object(object)
    }

    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        match self.kind {
            CieKind::Standard => self.render_standard(),
            CieKind::JointPublished => self.render_joint_published(),
            CieKind::DualPublished => self.render_dual_published(),
            CieKind::Identical => self.render_identical(),
            CieKind::Conference => self.render_conference(),
            CieKind::Proceedings => self.render_proceedings(),
            CieKind::TutorialBundle => format!(
                "CIE Tutorials Bundle {}",
                self.number.clone().unwrap_or_default()
            ),
            CieKind::Supplement => self.render_supplement(),
            CieKind::Corrigendum => self.render_corrigendum(),
            CieKind::Bundle => self.render_bundle(),
        }
    }

    /// The `urn:cie:…` URN (`Pubid::Cie::UrnGenerator`).
    pub fn to_urn(&self) -> String {
        let mut parts = vec!["urn".to_string(), "cie".to_string()];
        if let Some(special) = self.special_type_component() {
            parts.push(special.to_string());
        }
        if self.kind.has_s_prefix() && self.s_prefix {
            parts.push("s".to_string());
        }
        parts.push(self.publisher_component());
        if self.kind.has_code() {
            if let Some(code) = self.code_string() {
                parts.push(code);
            }
        }
        let year = self.year.clone();
        if let Some(year) = &year {
            parts.push(year.clone());
        }
        if self.kind.has_language() {
            if let Some(language) = &self.language {
                if let Some(code) = &language.code {
                    parts.push(code.to_lowercase());
                    if let Some(format) = &language.format {
                        parts.push(format.to_lowercase());
                    }
                } else {
                    parts.push(language.render().to_lowercase());
                }
            }
        }
        if self.kind.has_stage() {
            if let Some(stage) = &self.stage {
                parts.push(stage.to_lowercase());
            }
        }
        if year.is_some() {
            parts.push(format!("sep.{}", self.style));
        }
        if let Some(iec) = &self.iec_identifier {
            parts.push(format!("iec.{iec}"));
        }
        if let Some(iso) = &self.iso_reference {
            parts.push(format!("iso.{iso}"));
        }
        if let Some(doc_type) = &self.doc_type {
            parts.push(format!("doctype.{doc_type}"));
        }
        if self.kind == CieKind::Bundle && !self.ids.is_empty() {
            parts.push(format!("bundle.{}", self.to_human()));
        }
        if self.kind == CieKind::TutorialBundle {
            if let Some(number) = &self.number {
                parts.push(format!("tut-bundle.{number}"));
            }
        }
        parts.join(":")
    }

    /// `UrnGenerator#special_identifier_type_component`: the class-name
    /// regex order (the `Bundle$` arm also claims a tutorial bundle).
    fn special_type_component(&self) -> Option<&'static str> {
        match self.kind {
            CieKind::DualPublished => Some("dual-pub"),
            CieKind::Identical => Some("identical"),
            CieKind::JointPublished => Some("joint-pub"),
            CieKind::Bundle | CieKind::TutorialBundle => Some("bundle"),
            _ => None,
        }
    }

    /// `UrnGenerator#publisher_component`: the publisher token (always
    /// `cie`, its default) with the co-publisher(s) dashed behind it.
    fn publisher_component(&self) -> String {
        match &self.copublisher {
            Some(copublisher) => format!("cie-{}", copublisher.to_lowercase()),
            None => "cie".to_string(),
        }
    }

    /// `CodeAttributes#code_string`: `018.2`, `170-1`, `19/2.1`, `11664-1`.
    fn code_string(&self) -> Option<String> {
        let number = self.number.clone()?;
        let mut result = number;
        match (&self.part, &self.iteration) {
            (Some(part), Some(iteration)) => result.push_str(&format!("/{part}.{iteration}")),
            (None, Some(iteration)) => result.push_str(&format!(".{iteration}")),
            (Some(part), None) => {
                let separator = match self.part_separator.as_deref() {
                    Some("slash") => "/",
                    Some("dash") => "-",
                    _ => {
                        if self.style == "current" {
                            "-"
                        } else {
                            "/"
                        }
                    }
                };
                result.push_str(&format!("{separator}{part}"));
            }
            (None, None) => {}
        }
        Some(result)
    }

    /// `SingleIdentifier#date_sep_char`.
    fn date_sep_char(&self) -> &'static str {
        match self.style.as_str() {
            "legacy" => "-",
            "slash" => "/",
            _ => ":",
        }
    }

    // -----------------------------------------------------------------
    // The renders
    // -----------------------------------------------------------------

    fn render_standard(&self) -> String {
        let mut parts: Vec<String> = vec!["CIE".to_string()];
        if let Some(stage) = &self.stage {
            parts.push(stage.clone());
        }
        if self.d_prefix {
            parts.push(format!("D{}", self.code_string().unwrap_or_default()));
        } else {
            if self.s_prefix {
                parts.push("S".to_string());
            }
            if self.number.is_some() {
                parts.push(self.code_string().unwrap_or_default());
            }
        }
        let mut result = parts.join(" ");
        if let Some(language) = &self.language {
            if language.format.as_deref() == Some("slash") {
                result.push_str(&format!("/{}", language.code.clone().unwrap_or_default()));
            }
        }
        if let Some(language) = &self.language {
            if language.format.as_deref() == Some("slash_colon") {
                return format!(
                    "{result}/{}:{}",
                    language.code.clone().unwrap_or_default(),
                    self.year.clone().unwrap_or_default()
                );
            }
        }
        if self.year.is_some() && self.style == "slash" {
            return format!("{result}/{}", self.year.clone().unwrap_or_default());
        }
        if let Some(year) = &self.year {
            result.push_str(&format!("{}{year}", self.date_sep_char()));
        }
        if let Some(language) = &self.language {
            if language.format.as_deref() != Some("slash")
                && language.format.as_deref() != Some("slash_colon")
            {
                result.push_str(&language.render());
            }
        }
        result
    }

    fn render_joint_published(&self) -> String {
        let mut parts: Vec<String> = vec![
            "CIE".to_string(),
            self.copublisher.clone().unwrap_or_default(),
        ];
        if let Some(doc_type) = &self.doc_type {
            parts.push(doc_type.clone());
        }
        if let Some(stage) = &self.stage {
            parts.push(stage.clone());
        }
        if self.number.is_some() {
            let mut code = self.code_string().unwrap_or_default();
            if self.copublisher.as_deref() == Some("IEC") && self.part.is_some() {
                code = format!(
                    "{}.{}",
                    self.number.clone().unwrap_or_default(),
                    self.part.clone().unwrap_or_default()
                );
            }
            parts.push(code);
        }
        let mut result = parts.join(" ");
        if let Some(year) = &self.year {
            result.push_str(&format!("{}{year}", self.date_sep_char()));
        }
        if let Some(language) = &self.language {
            result.push_str(&language.render());
        }
        result
    }

    fn render_dual_published(&self) -> String {
        let mut parts: Vec<String> = vec!["CIE".to_string()];
        if self.s_prefix {
            parts.push("S".to_string());
        }
        if self.number.is_some() {
            parts.push(self.code_string().unwrap_or_default());
        }
        let mut result = parts.join(" ");
        if let Some(year) = &self.year {
            result.push_str(&format!("{}{year}", self.date_sep_char()));
        }
        if let Some(iec) = &self.iec_identifier {
            result.push_str(&format!("/IEC {iec}"));
        }
        result
    }

    fn render_identical(&self) -> String {
        let mut parts: Vec<String> = vec!["CIE".to_string()];
        if self.s_prefix {
            parts.push("S".to_string());
        }
        if self.number.is_some() {
            parts.push(self.code_string().unwrap_or_default());
        }
        let mut result = parts.join(" ");
        let language = self.language.as_ref();
        let language_format = language.and_then(|language| language.format.as_deref());
        if language.is_some()
            && (language_format == Some("slash_colon")
                || (language_format == Some("slash")
                    && self.year.is_some()
                    && self.style != "slash"))
        {
            result.push_str(&if language_format == Some("slash_colon") {
                format!(
                    "/{}:{}",
                    language.and_then(|l| l.code.clone()).unwrap_or_default(),
                    self.year.clone().unwrap_or_default()
                )
            } else {
                format!(
                    "/{}{}",
                    language.and_then(|l| l.code.clone()).unwrap_or_default(),
                    self.year.clone().unwrap_or_default()
                )
            });
        } else if language_format == Some("slash") {
            result.push_str(&format!(
                "/{}",
                language.and_then(|l| l.code.clone()).unwrap_or_default()
            ));
        } else if self.year.is_some() && self.style == "slash" {
            result.push_str(&format!("/{}", self.year.clone().unwrap_or_default()));
        } else if let Some(year) = &self.year {
            result.push_str(&format!("{}{year}", self.date_sep_char()));
        }
        if let Some(language) = &self.language {
            if language.format.as_deref() != Some("slash")
                && language.format.as_deref() != Some("slash_colon")
            {
                result.push_str(&language.render());
            }
        }
        if let Some(iso_reference) = &self.iso_reference {
            result.push_str(&format!(" (ISO {iso_reference})"));
        }
        result
    }

    fn render_conference(&self) -> String {
        let mut result = format!("CIE x{}", self.number.clone().unwrap_or_default());
        if let Some(year) = &self.year {
            result.push_str(&format!("{}{year}", self.date_sep_char()));
        }
        if let Some(amendment_number) = &self.amendment_number {
            result.push_str(&format!(" Amendment {amendment_number}"));
        }
        if let Some(variant) = &self.variant {
            result.push_str(&format!("/{variant}"));
        }
        result
    }

    fn render_proceedings(&self) -> String {
        match &self.conference {
            Some(conference) => format!(
                "CIE x{conference}-{}",
                self.number.clone().unwrap_or_default()
            ),
            None => format!(
                "CIE {} {}",
                self.number.clone().unwrap_or_default(),
                self.page.clone().unwrap_or_default()
            ),
        }
    }

    fn render_supplement(&self) -> String {
        let Some(base) = &self.base else {
            return String::new();
        };
        let mut parts: Vec<String> = vec!["CIE".to_string()];
        if let Some(stage) = &base.stage {
            parts.push(stage.clone());
        }
        let mut core = format!(
            "{}-SP{}",
            base.number.clone().unwrap_or_default(),
            self.number.clone().unwrap_or_default()
        );
        if let Some(part) = &self.part {
            core.push_str(&format!(".{part}"));
        }
        parts.push(core);
        let mut result = parts.join(" ");
        if let Some(language) = &base.language {
            if language.format.as_deref() == Some("slash_colon") {
                result.push_str(&format!("/{}", language.code.clone().unwrap_or_default()));
            }
        }
        if let Some(year) = &base.year {
            result.push_str(&format!(":{year}"));
        }
        result
    }

    fn render_corrigendum(&self) -> String {
        let base = self
            .base
            .as_deref()
            .map(CieIdentifier::to_human)
            .unwrap_or_default();
        let suffix = match &self.year {
            Some(year) => format!("/Cor{}:{year}", self.number.clone().unwrap_or_default()),
            None => format!("-Cor{}", self.number.clone().unwrap_or_default()),
        };
        format!("{base}{suffix}")
    }

    fn render_bundle(&self) -> String {
        if self.ids.is_empty() {
            return String::new();
        }
        let mut rendered = Vec::new();
        for (index, id) in self.ids.iter().enumerate() {
            let member = if id.base.is_some() {
                id.clone()
            } else {
                self.rebased(id)
            };
            let text = member.to_human();
            if index == 0 {
                rendered.push(text);
            } else {
                rendered.push(text.strip_prefix("CIE ").unwrap_or(&text).to_string());
            }
        }
        rendered.join(",")
    }

    /// `Bundle#rebased`: attach the bundle's shared base to a base-less
    /// member for rendering.
    fn rebased(&self, id: &CieIdentifier) -> CieIdentifier {
        let mut supplement = CieIdentifier::empty(CieKind::Supplement);
        supplement.base = self.base.clone();
        supplement.number = id.number.clone();
        supplement.part = id.part.clone();
        supplement
    }
}

// ---------------------------------------------------------------------------
// The pre-parse layer (`Pubid::Cie::Parser.normalize_input`)
// ---------------------------------------------------------------------------

/// `Parser.normalize_input`: strip, drop a `#` comment, collapse runs and
/// insert the missing colon of a `/E2007`-style language-year.
fn preprocess(input: &str) -> String {
    let stripped = input.trim();
    let without_comment = match stripped.find('#') {
        Some(index) => stripped[..index].trim_end(),
        None => stripped,
    };
    let collapsed = collapse_spaces(without_comment);
    language_year_re()
        .replace_all(&collapsed, |caps: &regex::Captures| {
            format!("/{}:{}", &caps[1], &caps[2])
        })
        .into_owned()
}

// ---------------------------------------------------------------------------
// The builder (`Pubid::Cie::Builder`)
// ---------------------------------------------------------------------------

/// A normalized bound map: the span-wrapped leaves scalarized, the
/// null-valued members dropped.
type Tree = Map<String, Value>;

/// `Builder#build`: the class dispatch, the attribute extraction and the
/// declared-key filter.
fn build(tree: &Tree, original: &str) -> Result<CieIdentifier> {
    if tree.contains_key("cor_number") {
        return Ok(build_corrigendum(tree));
    }
    if tree.contains_key("supplement_number") {
        return Ok(build_supplement(tree));
    }
    let mut attributes = extract_attributes(tree);
    let kind = if tree.contains_key("bundle_number") && !tree.contains_key("first_number") {
        CieKind::TutorialBundle
    } else if tree.contains_key("bundle_items") {
        let bundle = build_bundle(original.to_string())?;
        for (key, value) in bundle {
            attributes.insert(key, value);
        }
        CieKind::Bundle
    } else if tree.contains_key("paper_code") {
        CieKind::Proceedings
    } else if tree.contains_key("conference") {
        CieKind::Conference
    } else if tree.contains_key("iec_identifier") {
        CieKind::DualPublished
    } else if tree.contains_key("iso_reference") {
        CieKind::Identical
    } else if tree.contains_key("copublisher") {
        CieKind::JointPublished
    } else {
        CieKind::Standard
    };
    let mut id = CieIdentifier::empty(kind);
    apply_attributes(&mut id, attributes);
    Ok(id)
}

/// The narrowed attribute hash, applied onto the chosen class (the
/// reference's constructor refuses an unknown key; the builder selects
/// down to the declared ones).
fn apply_attributes(id: &mut CieIdentifier, mut attributes: Tree) {
    let take_str = |attributes: &mut Tree, key: &str| -> Option<String> {
        attributes
            .remove(key)
            .and_then(|value| value.as_str().map(str::to_string))
    };
    let take_bool = |attributes: &mut Tree, key: &str| -> bool {
        attributes.get(key).and_then(Value::as_bool) == Some(true)
    };
    let take_language = |attributes: &mut Tree| -> Option<CieLanguage> {
        attributes.remove("language").and_then(|value| match value {
            Value::Object(fields) => Some(CieLanguage {
                code: fields
                    .get("code")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                format: fields
                    .get("format")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                translation_year: fields
                    .get("translation_year")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            }),
            _ => None,
        })
    };
    id.style = take_str(&mut attributes, "style").unwrap_or_else(|| "current".to_string());
    id.year = take_str(&mut attributes, "year");
    id.number = take_str(&mut attributes, "number");
    id.part = take_str(&mut attributes, "part");
    id.iteration = take_str(&mut attributes, "iteration");
    id.part_separator = take_str(&mut attributes, "part_separator");
    if id.kind.has_s_prefix() {
        id.s_prefix = take_bool(&mut attributes, "s_prefix");
    }
    if id.kind.has_s_prefix() && id.kind == CieKind::Standard {
        id.d_prefix = take_bool(&mut attributes, "d_prefix");
    }
    if id.kind.has_language() {
        id.language = take_language(&mut attributes);
    }
    if id.kind.has_stage() {
        id.stage = take_str(&mut attributes, "stage");
    }
    if id.kind == CieKind::JointPublished {
        id.copublisher = take_str(&mut attributes, "copublisher");
        id.doc_type = take_str(&mut attributes, "doc_type");
    }
    if id.kind == CieKind::Identical {
        id.iso_reference = take_str(&mut attributes, "iso_reference");
    }
    if id.kind == CieKind::DualPublished {
        id.iec_identifier = take_str(&mut attributes, "iec_identifier");
    }
    if id.kind == CieKind::Conference {
        id.amendment_number = take_str(&mut attributes, "amendment_number");
        id.variant = take_str(&mut attributes, "variant");
    }
    if id.kind == CieKind::Proceedings {
        id.conference = take_str(&mut attributes, "conference");
        id.page = take_str(&mut attributes, "page");
    }
    if id.kind == CieKind::Bundle {
        if let Some(Value::Array(items)) = attributes.remove("ids") {
            id.ids = items
                .iter()
                .filter_map(|item| CieIdentifier::from_hash(item).ok())
                .collect();
        }
        if let Some(Value::Object(base)) = attributes.remove("base") {
            id.base = CieIdentifier::from_hash(&Value::Object(base))
                .ok()
                .map(Box::new);
        }
    }
}

/// `Builder#extract_attributes`: one attribute hash for every type.
fn extract_attributes(tree: &Tree) -> Tree {
    let mut attributes = Tree::new();
    let mut year_value: Option<String> = None;
    let mut date_sep: Option<&'static str> = None;

    if let Some(date_data) = tree.get("date_then_lang").and_then(flatten_group) {
        if let Some(current) = date_data.get("current_date").and_then(flatten_group) {
            year_value = field_str(&current, "year");
            date_sep = Some("colon");
        } else if let Some(legacy) = date_data.get("legacy_date").and_then(flatten_group) {
            year_value = field_str(&legacy, "year");
            date_sep = Some("dash");
        }
        if let Some(language) = language_from_group(&date_data) {
            attributes.insert("language".to_string(), language_to_value(&language));
        }
    } else if let Some(lang_data) = tree.get("lang_before").and_then(flatten_group) {
        if let Some(language) = language_from_group(&lang_data) {
            attributes.insert("language".to_string(), language_to_value(&language));
        }
        if let Some(current) = lang_data.get("current_date").and_then(flatten_group) {
            year_value = field_str(&current, "year");
            date_sep = Some("colon");
        } else if let Some(legacy) = lang_data.get("legacy_date").and_then(flatten_group) {
            year_value = field_str(&legacy, "year");
            date_sep = Some("dash");
        }
    } else if let Some(current) = tree.get("current_date").and_then(flatten_group) {
        year_value = field_str(&current, "year");
        date_sep = Some("colon");
    } else if let Some(legacy) = tree.get("legacy_date").and_then(flatten_group) {
        year_value = field_str(&legacy, "year");
        date_sep = Some("dash");
    } else if let Some(year) = tree.get("year").and_then(scalar_str) {
        year_value = Some(year.to_string());
        if let Some(copublisher) = tree.get("copublisher").and_then(scalar_str) {
            date_sep = Some(if copublisher == "IEC" {
                "dash"
            } else {
                "colon"
            });
        } else if tree.get("trailing_lang").is_some_and(is_group) {
            date_sep = Some("dash");
        } else {
            date_sep = Some(if year.parse::<u32>().unwrap_or(9999) <= 2001 {
                "dash"
            } else {
                "colon"
            });
        }
    } else if let Some(slash_year) = tree.get("slash_year").and_then(scalar_str) {
        year_value = Some(slash_year.to_string());
        date_sep = Some("slash");
    }

    let style = match date_sep {
        Some("colon") => "current",
        Some("dash") => "legacy",
        Some("slash") => "slash",
        _ => detect_style_fallback(tree),
    };
    attributes.insert("style".to_string(), style.into());
    if let Some(year) = year_value {
        attributes.insert("year".to_string(), year.into());
    }

    if let Some(number) = tree.get("number").and_then(scalar_str) {
        attributes.insert("number".to_string(), number.into());
        if let Some(part) = tree.get("part").and_then(scalar_str) {
            attributes.insert("part".to_string(), part.into());
        }
        if let Some(iteration) = tree.get("iteration").and_then(scalar_str) {
            attributes.insert("iteration".to_string(), iteration.into());
        }
        if tree.contains_key("slash_sep") {
            attributes.insert("part_separator".to_string(), "slash".into());
        } else if tree.contains_key("dash_sep") {
            attributes.insert("part_separator".to_string(), "dash".into());
        }
    }
    if let Some(conf_number) = tree.get("conf_number").and_then(scalar_str) {
        attributes.insert("number".to_string(), conf_number.into());
    }
    if let Some(paper_code) = tree.get("paper_code").and_then(scalar_str) {
        let paper_number = tree
            .get("paper_number")
            .and_then(scalar_str)
            .unwrap_or_default();
        attributes.insert(
            "number".to_string(),
            format!("{paper_code}{paper_number}").into(),
        );
        if let Some(conf_number) = tree.get("conf_number").and_then(scalar_str) {
            attributes.insert("conference".to_string(), conf_number.into());
        }
    }
    if let Some(page_range) = tree.get("page_range").and_then(scalar_str) {
        attributes.insert("page".to_string(), page_range.into());
    }
    if let Some(variant) = tree.get("variant").and_then(scalar_str) {
        attributes.insert("variant".to_string(), variant.into());
    }
    if tree.contains_key("d_prefix") {
        attributes.insert("d_prefix".to_string(), Value::Bool(true));
    }

    if let Some(language) = language_from_group(tree) {
        attributes.insert("language".to_string(), language_to_value(&language));
    } else if let Some(lang_code) = tree.get("lang_code").and_then(scalar_str) {
        let format = if tree.contains_key("lang_colon") {
            "slash_colon"
        } else {
            "slash"
        };
        let language = CieLanguage {
            code: Some(lang_code.to_string()),
            format: Some(format.to_string()),
            translation_year: None,
        };
        attributes.insert("language".to_string(), language_to_value(&language));
    }

    attributes.insert(
        "s_prefix".to_string(),
        Value::Bool(tree.get("s_prefix").is_some_and(|value| !value.is_null())),
    );
    if let Some(stage) = tree.get("stage").and_then(scalar_str) {
        attributes.insert("stage".to_string(), stage.into());
    }
    if let Some(doc_type) = tree.get("doc_type").and_then(scalar_str) {
        attributes.insert("doc_type".to_string(), doc_type.into());
    }
    if let Some(copublisher) = tree.get("copublisher").and_then(scalar_str) {
        attributes.insert("copublisher".to_string(), copublisher.into());
    }
    if let Some(iso_reference) = tree.get("iso_reference").and_then(scalar_str) {
        attributes.insert("iso_reference".to_string(), iso_reference.into());
    }
    if let Some(iec_identifier) = tree.get("iec_identifier").and_then(scalar_str) {
        attributes.insert("iec_identifier".to_string(), iec_identifier.into());
    }
    if let Some(supplement_number) = tree.get("supplement_number").and_then(scalar_str) {
        attributes.insert("supplement_number".to_string(), supplement_number.into());
        if let Some(supplement_part) = tree.get("supplement_part").and_then(scalar_str) {
            attributes.insert("supplement_part".to_string(), supplement_part.into());
        }
        if let Some(base_number) = tree.get("base_number").and_then(scalar_str) {
            attributes.insert("base_number".to_string(), base_number.into());
        }
    }
    if let Some(cor_number) = tree.get("cor_number").and_then(scalar_str) {
        attributes.insert("cor_number".to_string(), cor_number.into());
        if let Some(cor_year) = tree.get("cor_year").and_then(scalar_str) {
            attributes.insert("cor_year".to_string(), cor_year.into());
        }
        if let Some(base_number) = tree.get("base_number").and_then(scalar_str) {
            attributes.insert("base_number".to_string(), base_number.into());
        }
        if let Some(base_year) = tree.get("base_year").and_then(scalar_str) {
            attributes.insert("base_year".to_string(), base_year.into());
        }
        if let Some(base_supplement) = tree.get("base_supplement").and_then(scalar_str) {
            attributes.insert("base_supplement".to_string(), base_supplement.into());
        }
        if let Some(base_supplement_part) = tree.get("base_supplement_part").and_then(scalar_str) {
            attributes.insert(
                "base_supplement_part".to_string(),
                base_supplement_part.into(),
            );
        }
    }
    if let Some(amd_number) = tree.get("amd_number").and_then(scalar_str) {
        attributes.insert("amendment_number".to_string(), amd_number.into());
    }
    if let Some(bundle_number) = tree.get("bundle_number").and_then(scalar_str) {
        attributes.insert("number".to_string(), bundle_number.into());
    }
    if let Some(trailing) = tree.get("trailing_lang").and_then(flatten_group) {
        if let Some(language) = language_from_group(&trailing) {
            attributes.insert("language".to_string(), language_to_value(&language));
        }
    }
    attributes
}

/// `Builder#detect_style_fallback`.
fn detect_style_fallback(tree: &Tree) -> &'static str {
    if let Some(year) = tree.get("year").and_then(scalar_str) {
        return if year.parse::<u32>().unwrap_or(9999) <= 2001 {
            "legacy"
        } else {
            "current"
        };
    }
    for key in ["current_date", "legacy_date"] {
        if let Some(group) = tree.get(key).and_then(flatten_group) {
            if let Some(year) = field_str(&group, "year") {
                return if year.parse::<u32>().unwrap_or(9999) <= 2001 {
                    "legacy"
                } else {
                    "current"
                };
            }
        }
    }
    "current"
}

/// A captured language group: `language_paren_year` / `language_paren` /
/// `language_slash` in whatever nesting it arrives.
fn language_from_group(group: &Tree) -> Option<CieLanguage> {
    if let Some(paren_year) = group.get("language_paren_year").and_then(flatten_group) {
        return Some(CieLanguage {
            code: field_str(&paren_year, "lang_code"),
            format: Some("paren_year".to_string()),
            translation_year: field_str(&paren_year, "trans_year"),
        });
    }
    if let Some(paren) = group.get("language_paren").and_then(flatten_group) {
        return Some(CieLanguage {
            code: field_str(&paren, "lang_code"),
            format: Some("paren".to_string()),
            translation_year: None,
        });
    }
    if let Some(slash) = group.get("language_slash").and_then(flatten_group) {
        return Some(CieLanguage {
            code: field_str(&slash, "lang_code"),
            format: Some("slash".to_string()),
            translation_year: None,
        });
    }
    None
}

fn language_to_value(language: &CieLanguage) -> Value {
    language.to_hash()
}

/// A nested capture group: an object, or an array of objects merged in
/// order (parslet's repeat-group shape).
fn flatten_group(value: &Value) -> Option<Tree> {
    match value {
        Value::Object(fields) => Some(fields.clone()),
        Value::Array(items) => {
            let mut merged = Tree::new();
            let mut any = false;
            for item in items {
                if let Value::Object(fields) = item {
                    any = true;
                    for (key, value) in fields {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            }
            any.then_some(merged)
        }
        _ => None,
    }
}

/// The leaf string of a nested field (a scalar capture, or a span-wrapped
/// leaf already scalarized).
fn field_str(group: &Tree, key: &str) -> Option<String> {
    group.get(key).and_then(scalar_str).map(str::to_string)
}

/// A scalar string out of a value, trimmed (`s()` in the pubid-ts delta); an
/// empty capture is absent. The artifact spells `stage` / `s_prefix` with a
/// trailing space (`DIS `, `S `).
fn scalar_str(value: &Value) -> Option<&str> {
    match value {
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then_some(trimmed)
        }
        _ => None,
    }
}

fn is_group(value: &Value) -> bool {
    matches!(value, Value::Object(_) | Value::Array(_))
}

/// `Builder#build_supplement`: the base Standard nests under the `-SPn`
/// wrapper.
fn build_supplement(tree: &Tree) -> CieIdentifier {
    let a = extract_attributes(tree);
    let mut base = CieIdentifier::empty(CieKind::Standard);
    base.number = str_field(&a, "base_number");
    base.stage = str_field(&a, "stage");
    base.s_prefix = a.get("s_prefix").and_then(Value::as_bool) == Some(true);
    base.language = a.get("language").and_then(value_language);
    base.year = str_field(&a, "year");
    base.style = "current".to_string();

    let mut supplement = CieIdentifier::empty(CieKind::Supplement);
    supplement.base = Some(Box::new(base));
    supplement.number = str_field(&a, "supplement_number");
    supplement.part = str_field(&a, "supplement_part");
    supplement
}

/// `Builder#build_corrigendum`: the `/CorN` wrapper over a Standard or a
/// Supplement.
fn build_corrigendum(tree: &Tree) -> CieIdentifier {
    let a = extract_attributes(tree);
    let mut base_std = CieIdentifier::empty(CieKind::Standard);
    base_std.number = str_field(&a, "base_number");
    base_std.year = str_field(&a, "base_year");
    base_std.style = "current".to_string();

    let base = if a.get("base_supplement").is_some() {
        let mut supplement = CieIdentifier::empty(CieKind::Supplement);
        supplement.base = Some(Box::new(base_std));
        supplement.number = str_field(&a, "base_supplement");
        supplement.part = str_field(&a, "base_supplement_part");
        supplement
    } else {
        base_std
    };

    let mut corrigendum = CieIdentifier::empty(CieKind::Corrigendum);
    corrigendum.base = Some(Box::new(base));
    corrigendum.number = str_field(&a, "cor_number");
    corrigendum.year = str_field(&a, "cor_year");
    corrigendum
}

/// `Builder#build_bundle`: parse each comma member, hoist the shared base
/// onto the bundle and keep only the differing supplement number / part.
fn build_bundle(original: String) -> Result<Tree> {
    let mut members = Vec::new();
    for (index, item) in original.split(',').enumerate() {
        let reference = if index == 0 {
            item.trim().to_string()
        } else {
            format!("CIE {}", item.trim())
        };
        members.push(CieIdentifier::parse(&reference)?);
    }
    let bases: Vec<Option<&CieIdentifier>> = members.iter().map(|m| m.base.as_deref()).collect();
    if bases.iter().any(Option::is_none) {
        return Ok(ids_only(&members));
    }
    let first = bases[0].expect("base").to_hash();
    if !bases
        .iter()
        .all(|base| base.expect("base").to_hash() == first)
    {
        return Ok(ids_only(&members));
    }
    let shared = bases[0].expect("base");
    let mut ids = Vec::new();
    for member in &members {
        let mut supplement = CieIdentifier::empty(CieKind::Supplement);
        supplement.number = member.number.clone();
        supplement.part = member.part.clone();
        ids.push(supplement);
    }
    let mut out = Tree::new();
    out.insert("base".to_string(), shared.to_hash());
    out.insert(
        "ids".to_string(),
        Value::Array(ids.iter().map(CieIdentifier::to_hash).collect()),
    );
    Ok(out)
}

fn ids_only(members: &[CieIdentifier]) -> Tree {
    let mut out = Tree::new();
    out.insert(
        "ids".to_string(),
        Value::Array(members.iter().map(CieIdentifier::to_hash).collect()),
    );
    out
}

fn str_field(attributes: &Tree, key: &str) -> Option<String> {
    attributes
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn value_language(value: &Value) -> Option<CieLanguage> {
    match value {
        Value::Object(fields) => Some(CieLanguage {
            code: fields
                .get("code")
                .and_then(Value::as_str)
                .map(str::to_string),
            format: fields
                .get("format")
                .and_then(Value::as_str)
                .map(str::to_string),
            translation_year: fields
                .get("translation_year")
                .and_then(Value::as_str)
                .map(str::to_string),
        }),
        _ => None,
    }
}

/// The artifact's bound map → the builder tree (the span-wrapped leaves
/// scalarized, a top-level capture array folded, the null-valued members
/// dropped).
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

/// The whitespace collapse the pre-parse ends with.
fn collapse_spaces(input: &str) -> String {
    spaces_re().replace_all(input, " ").trim().to_string()
}

use std::sync::OnceLock;

fn language_year_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"/(E|F|G|DE|ES|CN|RU|FR)(\d{4})").expect("language-year pattern")
    })
}

fn spaces_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"\s+").expect("spaces pattern"))
}

#[cfg(test)]
mod tests {
    use super::{CieIdentifier, CieKind};
    use serde_json::json;

    fn parse(input: &str) -> CieIdentifier {
        CieIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_standard_faces() {
        let dated = parse("CIE 015:2018");
        assert_eq!(dated.kind, CieKind::Standard);
        assert_eq!(dated.number.as_deref(), Some("015"));
        assert_eq!(dated.year.as_deref(), Some("2018"));
        assert_eq!(
            dated.to_hash(),
            json!({
                "_type": "pubid:cie:standard",
                "number": "015",
                "year": "2018",
            })
        );
        assert_eq!(dated.to_human(), "CIE 015:2018");

        // The legacy dash era.
        let legacy = parse("CIE 001-1980");
        assert_eq!(legacy.style, "legacy");
        assert_eq!(legacy.to_human(), "CIE 001-1980");
        // Undated.
        assert_eq!(parse("CIE 015").to_human(), "CIE 015");
        // The S-prefixed standard with a slash-colon language.
        let s = parse("CIE S 017/E:2011");
        assert!(s.s_prefix);
        assert_eq!(
            s.to_hash()["language"],
            json!({"code": "E", "format": "slash_colon"})
        );
        assert_eq!(s.to_human(), "CIE S 017/E:2011");
        assert_eq!(
            s.to_urn(),
            "urn:cie:s:cie:017:2011:e:slash_colon:sep.current"
        );
    }

    #[test]
    fn the_other_classes() {
        let joint = parse("CIE ISO 10916:2024");
        assert_eq!(joint.kind, CieKind::JointPublished);
        assert_eq!(joint.copublisher.as_deref(), Some("ISO"));
        assert_eq!(joint.to_human(), "CIE ISO 10916:2024");

        let dual = parse("CIE S 009:2002/IEC 62471:2006");
        assert_eq!(dual.kind, CieKind::DualPublished);
        assert_eq!(dual.iec_identifier.as_deref(), Some("62471:2006"));
        assert_eq!(dual.to_human(), "CIE S 009:2002/IEC 62471:2006");

        let identical = parse("CIE S 006.1/1998 (ISO 16508:1999)");
        assert_eq!(identical.kind, CieKind::Identical);
        assert_eq!(identical.iteration.as_deref(), Some("1"));
        assert_eq!(identical.style, "slash");
        assert_eq!(identical.to_human(), "CIE S 006.1/1998 (ISO 16508:1999)");

        let conference = parse("CIE x005-1992");
        assert_eq!(conference.kind, CieKind::Conference);
        assert_eq!(conference.to_human(), "CIE x005-1992");

        let proceedings = parse("CIE OP02 1-5");
        assert_eq!(proceedings.kind, CieKind::Proceedings);
        assert_eq!(proceedings.number.as_deref(), Some("OP02"));
        assert_eq!(proceedings.page.as_deref(), Some("1-5"));
        assert_eq!(proceedings.to_human(), "CIE OP02 1-5");

        let tutorial = parse("CIE Tutorials Bundle 1");
        assert_eq!(tutorial.kind, CieKind::TutorialBundle);
        assert_eq!(tutorial.number.as_deref(), Some("1"));
        assert_eq!(tutorial.to_human(), "CIE Tutorials Bundle 1");
        assert_eq!(tutorial.to_urn(), "urn:cie:bundle:cie:tut-bundle.1");
    }

    #[test]
    fn the_supplements_and_the_bundle() {
        let supplement = parse("CIE 121-SP1:2009");
        assert_eq!(supplement.kind, CieKind::Supplement);
        assert_eq!(supplement.number.as_deref(), Some("1"));
        assert_eq!(supplement.to_human(), "CIE 121-SP1:2009");

        let corrigendum = parse("CIE 232:2019/Cor1:2020");
        assert_eq!(corrigendum.kind, CieKind::Corrigendum);
        assert_eq!(corrigendum.to_human(), "CIE 232:2019/Cor1:2020");

        let dash = parse("CIE 249:2022-Cor1");
        assert_eq!(dash.kind, CieKind::Corrigendum);
        assert_eq!(dash.to_human(), "CIE 249:2022-Cor1");

        let bundle = parse("CIE 198-SP1.1:2011,198-SP1.2:2011");
        assert_eq!(bundle.kind, CieKind::Bundle);
        assert_eq!(bundle.ids.len(), 2);
        assert_eq!(bundle.to_human(), "CIE 198-SP1.1:2011,198-SP1.2:2011");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "CIE 015:2018",
            "CIE 001-1980",
            "CIE S 017/E:2011",
            "CIE S 006.1/1998 (ISO 16508:1999)",
            "CIE ISO 10916:2024",
            "CIE x005-1992",
            "CIE OP02 1-5",
            "CIE Tutorials Bundle 1",
            "CIE 121-SP1:2009",
            "CIE 232:2019/Cor1:2020",
            "CIE 249:2022-Cor1",
            "CIE 198-SP1.1:2011,198-SP1.2:2011",
        ] {
            let id = parse(input);
            let rebuilt = CieIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in ["", "nonsense", "ISO 9001:2015"] {
            assert!(
                CieIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }
}
