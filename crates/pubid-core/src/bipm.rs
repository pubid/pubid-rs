//! The bipm flavor: the International Bureau of Weights and Measures'
//! publications — the committee documents (Recommendations, Resolutions,
//! Decisions, Actions and Statements of the CGPM and the consultative
//! committees), the committee meetings, the Metrologia journal, the SI
//! Brochure (and its appendices / derived products), the mises en pratique
//! (MEP) and the Consultative-Committee guides.
//!
//! The artifact binds one branch per parse shape (`committee_short`,
//! `committee_prefixed`, `committee_long_en`, `committee_bare`,
//! `committee_long_fr`, `meeting_en`, `meeting_fr`, `metrologia`,
//! `si_brochure`, `si_brochure_variant`, `si_brochure_section`,
//! `si_brochure_ordinal_edition`, `si_brochure_bare_edition`, `mep`,
//! `guide`) whose nested node carries the leaf captures; the builder
//! dispatches on which key arrived, exactly as `Pubid::Bipm::Builder`.
//!
//! Two pre-parse folds run before the grammar: the `update_codes` map
//! (`CIPM/2005-06(REV)` → `CIPM 2005-06`, the docnumber-style MRA
//! spellings) and the builder's alias normalisations — a historic
//! committee name (`CCDS` → `CCTF`) and a two-letter language code
//! (`EN` → `E`, `FR` → `F`) never reach an attribute.
//!
//! The hash is the flat `key_value` table of `Pubid::Bipm::Identifier`:
//! every family's attributes live on one class and the unused ones drop
//! (`form: short` is the default; a nil attribute never serializes). The
//! `year` is an INTEGER.
//!
//! The URNs are the guide-of-record's `v1` faces (`pubid#694` ruling R2):
//! `urn:bipm:v1:{group}:{type-word}:{identifier}[:{year}]` for a committee
//! document (the lowercase English type name — `decision`, never `DECN` —
//! and an empty type segment for the bare MRA form),
//! `urn:bipm:v1:{group}:meeting:{n}[:{year}]` for a meeting,
//! `urn:bipm:v1:metrologia:{volume}[:{issue}[:{article}]]` and
//! `urn:bipm:v1:bipm:si-brochure:{edition-no-e}:{version-no-v}:{year}` for
//! the brochure. The MEP and the guide have no URN (the reference raises).

use serde_json::{Map, Value};

use crate::artifact::bipm_artifact;
use crate::bound::optional_hash_str;
use crate::error::{Error, Result};

/// The `_type` prefix every bipm tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:bipm:";

/// The artifact entry the grammar exposes.
pub const ENTRY: &str = "identifier";

/// The committee acronyms BIPM owns (JCGM excluded).
pub const GROUPS: &[&str] = &[
    "CIPM", "CGPM", "JCRB", "CCTF", "CCQM", "CCT", "CCL", "CCAUV", "CCU", "CCM", "CCEM", "CCPR",
    "CCRI",
];

/// Committee-document type codes.
pub const TYPE_CODES: &[&str] = &["REC", "RES", "DECN", "ACT", "DECL"];

/// The printed English long-form names (`TYPE_NAME_EN`).
pub fn type_name_en(code: &str) -> Option<&'static str> {
    Some(match code {
        "REC" => "Recommendation",
        "RES" => "Resolution",
        "DECN" => "Decision",
        "ACT" => "Action",
        "DECL" => "Statement",
        _ => return None,
    })
}

/// The printed French long-form names (`TYPE_NAME_FR`).
pub fn type_name_fr(code: &str) -> Option<&'static str> {
    Some(match code {
        "REC" => "Recommandation",
        "RES" => "Résolution",
        "DECN" => "Décision",
        "ACT" => "Action",
        "DECL" => "Statement",
        _ => return None,
    })
}

/// `TYPE_WORD_TO_CODE`: every printed type word (abbreviation, English
/// name, French name, alias) → its code.
pub fn type_word_to_code(word: &str) -> Option<&'static str> {
    Some(match word {
        "REC" | "Recommendation" | "Recommandation" => "REC",
        "RES" | "Resolution" | "Résolution" => "RES",
        "DECN" | "Decision" | "Décision" => "DECN",
        "ACT" | "Action" => "ACT",
        "DECL" | "Statement" | "Declaration" | "Déclaration" => "DECL",
        _ => return None,
    })
}

/// The historic committee-name aliases resolved at parse time.
fn normalize_group(token: &str) -> String {
    match token {
        "CCDS" => "CCTF".to_string(),
        other => other.to_string(),
    }
}

/// The two-letter language aliases resolved at parse time.
fn normalize_language(token: Option<&str>) -> Option<String> {
    token.map(|code| match code {
        "EN" => "E".to_string(),
        "FR" => "F".to_string(),
        other => other.to_string(),
    })
}

/// `update_codes` — the docnumber-style MRA spellings.
fn apply_update_codes(input: &str) -> String {
    match input {
        "CIPM/2005-06(REV)" => "CIPM 2005-06".to_string(),
        "CIPM 2005-06(REV)" => "CIPM 2005-06".to_string(),
        other => other.to_string(),
    }
}

/// The six BIPM document families.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BipmKind {
    /// A committee document (Recommendation, Resolution, …).
    CommitteeDocument,
    /// A committee meeting.
    Meeting,
    /// A Metrologia journal article.
    MetrologiaArticle,
    /// The SI Brochure (or an appendix / derived product).
    SiBrochure,
    /// A mise en pratique (or its report variant).
    Mep,
    /// A Consultative-Committee guide.
    Guide,
}

impl BipmKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            BipmKind::CommitteeDocument => "pubid:bipm:committee-document",
            BipmKind::Meeting => "pubid:bipm:meeting",
            BipmKind::MetrologiaArticle => "pubid:bipm:metrologia-article",
            BipmKind::SiBrochure => "pubid:bipm:si-brochure",
            BipmKind::Mep => "pubid:bipm:mep",
            BipmKind::Guide => "pubid:bipm:guide",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Some(match tag {
            "pubid:bipm:committee-document" => BipmKind::CommitteeDocument,
            "pubid:bipm:meeting" => BipmKind::Meeting,
            "pubid:bipm:metrologia-article" => BipmKind::MetrologiaArticle,
            "pubid:bipm:si-brochure" => BipmKind::SiBrochure,
            "pubid:bipm:mep" => BipmKind::Mep,
            "pubid:bipm:guide" => BipmKind::Guide,
            _ => return None,
        })
    }
}

/// A BIPM identifier — one of the six families; every family's attribute
/// lives on the one flat table (unused ones are nil and drop from the hash).
#[derive(Debug, Clone, PartialEq)]
pub struct BipmIdentifier {
    /// The family.
    pub kind: BipmKind,
    /// The committee acronym (`CIPM`, `CGPM`, …).
    pub group: Option<String>,
    /// The committee-document type code (`REC`, `RES`, `DECN`, `ACT`, `DECL`).
    pub type_code: Option<String>,
    /// The document number (the index key); a Metrologia article's `number`
    /// is its volume.
    pub number: Option<String>,
    /// The publication year (an integer in the hash).
    pub year: Option<i64>,
    /// The language code (`E` / `F`); nil is language-neutral.
    pub language: Option<String>,
    /// The surface style of a committee document: `short` (default) or `long`.
    pub form: String,
    /// The Metrologia issue (`1`, `1A`).
    pub issue: Option<String>,
    /// The Metrologia article number.
    pub article: Option<String>,
    /// The SI Brochure edition (`9e`).
    pub edition: Option<String>,
    /// The SI Brochure version (`v3.01`).
    pub version: Option<String>,
    /// The SI Brochure year range (`2019/2024`).
    pub years: Option<String>,
    /// The SI Brochure derived variant (`Appendix 3`, `Concise`, `FAQ`).
    pub variant: Option<String>,
    /// The MEP unit code (`S1`, `KUPRTM`).
    pub mep_code: Option<String>,
    /// The MEP report code (`BIPM-2019/05`).
    pub report_code: Option<String>,
    /// The guide kind (`MeP`, `RSI`).
    pub guide_kind: Option<String>,
    /// The `Appendix N` tail.
    pub appendix: Option<String>,
    /// The `Annex N` tail.
    pub annex: Option<String>,
    /// The `Part N.M` tail.
    pub part: Option<String>,
    /// The standoc bibdata structured-identifier `<subpart>` component: the
    /// second half of the part-subpart dash form of `number` (pubid#960).
    /// Parsed identifiers never set it; it serializes like `part` does.
    pub subpart: Option<String>,
}

impl BipmIdentifier {
    /// An empty identifier of the given family.
    fn empty(kind: BipmKind) -> Self {
        BipmIdentifier {
            kind,
            group: None,
            type_code: None,
            number: None,
            year: None,
            language: None,
            form: "short".to_string(),
            issue: None,
            article: None,
            edition: None,
            version: None,
            years: None,
            variant: None,
            mep_code: None,
            report_code: None,
            guide_kind: None,
            appendix: None,
            annex: None,
            part: None,
            subpart: None,
        }
    }

    /// Parse an input spelling (`Pubid::Bipm::Identifier.parse`).
    pub fn parse(input: &str) -> Result<Self> {
        let normalized = apply_update_codes(input);
        let artifact = bipm_artifact()?;
        let bound = artifact.parse_and_bind(ENTRY, &normalized)?;
        let tree = bound_tree(&bound);
        build(&tree)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = BipmKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not a bipm class: {tag:?}"),
        })?;
        let mut id = Self::empty(kind);
        id.group = optional_hash_str(hash, "group").map(str::to_string);
        id.type_code = optional_hash_str(hash, "type_code").map(str::to_string);
        id.number = optional_hash_str(hash, "number").map(str::to_string);
        id.year = match hash.get("year") {
            None | Some(Value::Null) => None,
            Some(Value::Number(number)) => {
                Some(number.as_i64().ok_or_else(|| Error::InvalidHash {
                    detail: format!("year is not an integer: {number}"),
                })?)
            }
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "year is not an integer".to_string(),
                })
            }
        };
        id.language = optional_hash_str(hash, "language").map(str::to_string);
        id.form = optional_hash_str(hash, "form")
            .unwrap_or("short")
            .to_string();
        id.issue = optional_hash_str(hash, "issue").map(str::to_string);
        id.article = optional_hash_str(hash, "article").map(str::to_string);
        id.edition = optional_hash_str(hash, "edition").map(str::to_string);
        id.version = optional_hash_str(hash, "version").map(str::to_string);
        id.years = optional_hash_str(hash, "years").map(str::to_string);
        id.variant = optional_hash_str(hash, "variant").map(str::to_string);
        id.mep_code = optional_hash_str(hash, "mep_code").map(str::to_string);
        id.report_code = optional_hash_str(hash, "report_code").map(str::to_string);
        id.guide_kind = optional_hash_str(hash, "guide_kind").map(str::to_string);
        id.appendix = optional_hash_str(hash, "appendix").map(str::to_string);
        id.annex = optional_hash_str(hash, "annex").map(str::to_string);
        id.part = optional_hash_str(hash, "part").map(str::to_string);
        id.subpart = optional_hash_str(hash, "subpart").map(str::to_string);
        Ok(id)
    }

    /// The canonical hash: the flat `key_value` table, the defaults and
    /// nils dropped.
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        put(&mut object, "group", &self.group);
        put(&mut object, "type_code", &self.type_code);
        put(&mut object, "number", &self.number);
        if let Some(year) = self.year {
            object.insert("year".into(), Value::Number(year.into()));
        }
        put(&mut object, "language", &self.language);
        if self.form != "short" {
            object.insert("form".into(), self.form.clone().into());
        }
        put(&mut object, "issue", &self.issue);
        put(&mut object, "article", &self.article);
        put(&mut object, "edition", &self.edition);
        put(&mut object, "version", &self.version);
        put(&mut object, "years", &self.years);
        put(&mut object, "variant", &self.variant);
        put(&mut object, "mep_code", &self.mep_code);
        put(&mut object, "report_code", &self.report_code);
        put(&mut object, "guide_kind", &self.guide_kind);
        put(&mut object, "appendix", &self.appendix);
        put(&mut object, "annex", &self.annex);
        put(&mut object, "part", &self.part);
        put(&mut object, "subpart", &self.subpart);
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Bipm::Renderer`).
    pub fn to_human(&self) -> String {
        match self.kind {
            BipmKind::CommitteeDocument => self.render_committee(),
            BipmKind::Meeting => self.render_meeting(),
            BipmKind::MetrologiaArticle => self.render_metrologia(),
            BipmKind::SiBrochure => self.render_si_brochure(),
            BipmKind::Mep => self.render_mep(),
            BipmKind::Guide => self.render_guide(),
        }
    }

    /// The `urn:bipm:v1:…` URN; `None` for the MEP and the guide (the
    /// reference raises — the guide defines no shape for them).
    pub fn to_urn(&self) -> Option<String> {
        match self.kind {
            BipmKind::CommitteeDocument => Some(self.urn_committee()),
            BipmKind::Meeting => Some(self.urn_meeting()),
            BipmKind::MetrologiaArticle => Some(self.urn_metrologia()),
            BipmKind::SiBrochure => Some(self.urn_si_brochure()),
            BipmKind::Mep | BipmKind::Guide => None,
        }
    }

    /// `MetrologiaArticle#volume`: the volume, derived from `number`.
    pub fn volume(&self) -> Option<i64> {
        let number = self.number.as_deref()?;
        number.parse::<i64>().ok()
    }

    // -----------------------------------------------------------------
    // The renders
    // -----------------------------------------------------------------

    fn number_segment(&self) -> String {
        match &self.number {
            Some(number) => format!(" {number}"),
            None => String::new(),
        }
    }

    /// The optional ` (<year>[, <lang>])` segment; `lang` is the trailing
    /// `, E` / `, F` suffix the short committee form carries.
    fn year_segment(&self, lang: &str) -> String {
        match self.year {
            Some(year) => format!(" ({year}{lang})"),
            None => String::new(),
        }
    }

    fn render_committee(&self) -> String {
        if self.form == "long" {
            return self.render_committee_long();
        }
        let lang = match &self.language {
            Some(language) => format!(", {language}"),
            None => String::new(),
        };
        let type_word = match &self.type_code {
            Some(code) => format!(" {code}"),
            None => String::new(),
        };
        format!(
            "{}{}{}{}{}",
            self.group.clone().unwrap_or_default(),
            type_word,
            self.number_segment(),
            self.appendix_segment(),
            self.year_segment(&lang)
        )
    }

    /// The complement tail ` A{appendix}[.{annex}]` (a committee document's
    /// resource-specific-id numbering).
    fn appendix_segment(&self) -> String {
        match &self.appendix {
            Some(appendix) => {
                let annex = match &self.annex {
                    Some(annex) => format!(".{annex}"),
                    None => String::new(),
                };
                format!(" A{appendix}{annex}")
            }
            None => String::new(),
        }
    }

    fn render_committee_long(&self) -> String {
        let group = self.group.clone().unwrap_or_default();
        if self.language.as_deref() == Some("F") {
            let name = self
                .type_code
                .as_deref()
                .and_then(type_name_fr)
                .unwrap_or("")
                .to_string();
            if self.number.is_some() {
                return format!("{name} {group}/{}", self.number.clone().unwrap_or_default())
                    + &self.year_segment("");
            }
            let connective = if group == "CGPM" { "de la" } else { "du" };
            return format!(
                "{name}{} {connective} {group}{}",
                self.number_segment(),
                self.year_segment("")
            );
        }
        let name = self
            .type_code
            .as_deref()
            .and_then(type_name_en)
            .unwrap_or("")
            .to_string();
        format!(
            "{group} {name}{}{}",
            self.number_segment(),
            self.year_segment("")
        )
    }

    fn render_meeting(&self) -> String {
        let group = self.group.clone().unwrap_or_default();
        let number = self.number.clone().unwrap_or_default();
        if self.language.as_deref() == Some("F") {
            return format!(
                "{group} {number}<sup>e</sup> réunion{}",
                self.year_segment("")
            );
        }
        format!(
            "{group} {number}{} Meeting{}",
            ordinal_suffix(&number),
            self.year_segment("")
        )
    }

    fn render_metrologia(&self) -> String {
        let mut result = "Metrologia".to_string();
        if let Some(volume) = self.volume() {
            result.push_str(&format!(" {volume}"));
        }
        if let Some(issue) = &self.issue {
            result.push_str(&format!(" {issue}"));
        }
        if let Some(article) = &self.article {
            result.push_str(&format!(" {article}"));
        }
        result
    }

    fn render_si_brochure(&self) -> String {
        if let Some(variant) = &self.variant {
            return format!("BIPM SI Brochure {variant}");
        }
        let Some(edition) = &self.edition else {
            let part = match &self.part {
                Some(part) => format!(" Part {part}"),
                None => String::new(),
            };
            return format!("BIPM SI Brochure{part}");
        };
        let phrase = if self.language.as_deref() == Some("F") {
            "sur le SI "
        } else {
            ""
        };
        let lang = match &self.language {
            Some(language) => format!(", {language}"),
            None => String::new(),
        };
        let version = match &self.version {
            Some(version) => format!(" {version}"),
            None => String::new(),
        };
        let tail = match &self.years {
            Some(years) => format!("{years}{lang}"),
            None => self.language.clone().unwrap_or_default(),
        };
        let mut result = format!("BIPM SI Brochure {phrase}{edition}{version}");
        if self.years.is_some() || self.language.is_some() {
            result.push_str(&format!(" ({tail})"));
        }
        result
    }

    fn render_mep(&self) -> String {
        let body = match &self.report_code {
            Some(report_code) => format!("Rapport {report_code}"),
            None => format!("SI MEP {}", self.mep_code.clone().unwrap_or_default()),
        };
        self.render_full_content(&body)
    }

    fn render_guide(&self) -> String {
        let body = format!(
            "{}-GD-{}-{}",
            self.group.clone().unwrap_or_default(),
            self.guide_kind.clone().unwrap_or_default(),
            self.number.clone().unwrap_or_default()
        );
        self.render_full_content(&body)
    }

    /// Wrap a short body in the `BIPM … Appendix N [Annex N] Part N.M`
    /// content form when the identifier carries the part tail.
    fn render_full_content(&self, body: &str) -> String {
        let Some(part) = &self.part else {
            return body.to_string();
        };
        let annex = match &self.annex {
            Some(annex) => format!(" Annex {annex}"),
            None => String::new(),
        };
        format!(
            "BIPM {body} Appendix {}{annex} Part {part}",
            self.appendix.clone().unwrap_or_default()
        )
    }

    // -----------------------------------------------------------------
    // The URNs
    // -----------------------------------------------------------------

    fn urn_committee(&self) -> String {
        let group = self.group.clone().unwrap_or_default().to_lowercase();
        let type_segment = match &self.type_code {
            Some(code) => type_name_en(code).unwrap_or(code).to_lowercase(),
            None => String::new(),
        };
        let mut parts = vec![
            "urn".to_string(),
            "bipm".to_string(),
            "v1".to_string(),
            group,
            type_segment,
            self.committee_number_segment(),
        ];
        if let Some(year) = self.year {
            parts.push(year.to_string());
        }
        parts.join(":")
    }

    /// The appendix/annex complement folds into the identifier segment as
    /// `-a{appendix}[.{annex}]`.
    fn committee_number_segment(&self) -> String {
        let number = self.number.clone().unwrap_or_default();
        match &self.appendix {
            Some(appendix) => {
                let annex = match &self.annex {
                    Some(annex) => format!(".{annex}"),
                    None => String::new(),
                };
                format!("{number}-a{appendix}{annex}")
            }
            None => number,
        }
    }

    fn urn_meeting(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "bipm".to_string(),
            "v1".to_string(),
            self.group.clone().unwrap_or_default().to_lowercase(),
            "meeting".to_string(),
            self.number.clone().unwrap_or_default(),
        ];
        if let Some(year) = self.year {
            parts.push(year.to_string());
        }
        parts.join(":")
    }

    fn urn_metrologia(&self) -> String {
        let mut parts = vec![
            "urn".to_string(),
            "bipm".to_string(),
            "v1".to_string(),
            "metrologia".to_string(),
            match self.volume() {
                Some(volume) => volume.to_string(),
                None => String::new(),
            },
        ];
        if let Some(issue) = &self.issue {
            parts.push(issue.clone());
        }
        if let Some(article) = &self.article {
            parts.push(article.clone());
        }
        parts.join(":")
    }

    fn urn_si_brochure(&self) -> String {
        let edition = match &self.edition {
            Some(edition) => edition.strip_suffix('e').unwrap_or(edition).to_string(),
            None => String::new(),
        };
        let version = match &self.version {
            Some(version) => version.strip_prefix('v').unwrap_or(version).to_string(),
            None => String::new(),
        };
        let year = match &self.years {
            Some(years) => years.split('/').next_back().unwrap_or("").to_string(),
            None => String::new(),
        };
        [
            "urn",
            "bipm",
            "v1",
            "bipm",
            "si-brochure",
            &edition,
            &version,
            &year,
        ]
        .join(":")
    }
}

/// `Meeting.ordinal_suffix`: the naive ordinal from the FIRST number
/// component's last digit (`11` → `st`, `12` → `nd`, `13` → `rd`, else
/// `th`; a range `22-23` uses the first component).
fn ordinal_suffix(number: &str) -> &'static str {
    let first = number.split('-').next().unwrap_or("");
    match first.chars().last() {
        Some('1') => "st",
        Some('2') => "nd",
        Some('3') => "rd",
        _ => "th",
    }
}

fn put(object: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        if !value.is_empty() {
            object.insert(key.to_string(), value.clone().into());
        }
    }
}

// ---------------------------------------------------------------------------
// The builder (`Pubid::Bipm::Builder`)
// ---------------------------------------------------------------------------

/// A normalized bound map: the span-wrapped leaves scalarized and the
/// null-valued members dropped.
type Tree = Map<String, Value>;

/// `Builder#build`: the branch dispatch.
fn build(tree: &Tree) -> Result<BipmIdentifier> {
    if tree.contains_key("committee_short") {
        return build_committee(tree, "committee_short", "short", None);
    }
    if tree.contains_key("committee_prefixed") {
        return build_committee(tree, "committee_prefixed", "short", None);
    }
    if tree.contains_key("committee_long_en") {
        return build_committee(tree, "committee_long_en", "long", Some("E"));
    }
    if tree.contains_key("committee_bare") {
        return build_committee(tree, "committee_bare", "short", None);
    }
    if tree.contains_key("committee_long_fr") {
        return build_committee(tree, "committee_long_fr", "long", Some("F"));
    }
    if tree.contains_key("meeting_en") {
        return build_meeting(tree, "meeting_en", None);
    }
    if tree.contains_key("meeting_fr") {
        return build_meeting(tree, "meeting_fr", Some("F"));
    }
    if tree.contains_key("metrologia") {
        let node = node_of(tree, "metrologia");
        let mut id = BipmIdentifier::empty(BipmKind::MetrologiaArticle);
        id.number = node_str(&node, "volume");
        id.issue = node_str(&node, "issue");
        id.article = node_str(&node, "article");
        return Ok(id);
    }
    if tree.contains_key("si_brochure") {
        let node = node_of(tree, "si_brochure");
        let edition = node_str(&node, "edition").unwrap_or_default();
        let mut id = BipmIdentifier::empty(BipmKind::SiBrochure);
        id.number = Some(edition.clone());
        id.edition = Some(edition);
        id.version = node_str(&node, "version");
        id.years = node_str(&node, "years");
        id.language = normalize_language(node_str(&node, "language").as_deref());
        return Ok(id);
    }
    if tree.contains_key("si_brochure_variant") {
        let node = node_of(tree, "si_brochure_variant");
        let variant = node_str(&node, "variant").unwrap_or_default();
        let mut id = BipmIdentifier::empty(BipmKind::SiBrochure);
        id.number = Some(variant.clone());
        id.variant = Some(variant);
        return Ok(id);
    }
    if tree.contains_key("si_brochure_section") {
        let node = node_of(tree, "si_brochure_section");
        let mut id = BipmIdentifier::empty(BipmKind::SiBrochure);
        id.part = node_str(&node, "part");
        return Ok(id);
    }
    if tree.contains_key("si_brochure_ordinal_edition") {
        let node = node_of(tree, "si_brochure_ordinal_edition");
        let ordinal = node_str(&node, "ordinal_edition").unwrap_or_default();
        let trimmed = ordinal
            .strip_suffix("st")
            .or_else(|| ordinal.strip_suffix("nd"))
            .or_else(|| ordinal.strip_suffix("rd"))
            .or_else(|| ordinal.strip_suffix("th"))
            .unwrap_or(&ordinal);
        let edition = format!("{trimmed}e");
        let mut id = BipmIdentifier::empty(BipmKind::SiBrochure);
        id.number = Some(edition.clone());
        id.edition = Some(edition);
        id.years = node_str(&node, "year");
        id.language = normalize_language(node_str(&node, "language").as_deref());
        return Ok(id);
    }
    if tree.contains_key("si_brochure_bare_edition") {
        let node = node_of(tree, "si_brochure_bare_edition");
        let edition = format!("{}e", node_str(&node, "bare_edition").unwrap_or_default());
        let mut id = BipmIdentifier::empty(BipmKind::SiBrochure);
        id.number = Some(edition.clone());
        id.edition = Some(edition);
        id.years = node_str(&node, "year");
        id.language = normalize_language(node_str(&node, "language").as_deref());
        return Ok(id);
    }
    if tree.contains_key("mep") {
        let node = node_of(tree, "mep");
        let mep_code = node_str(&node, "mep_code");
        let report_code = node_str(&node, "report_code");
        let mut id = BipmIdentifier::empty(BipmKind::Mep);
        id.number = mep_code.clone().or_else(|| report_code.clone());
        id.mep_code = mep_code;
        id.report_code = report_code;
        id.appendix = node_str(&node, "appendix");
        id.annex = node_str(&node, "annex");
        id.part = node_str(&node, "part");
        return Ok(id);
    }
    if tree.contains_key("guide") {
        let node = node_of(tree, "guide");
        let mut id = BipmIdentifier::empty(BipmKind::Guide);
        id.group = node_str(&node, "group").map(|group| normalize_group(&group));
        id.guide_kind = node_str(&node, "guide_kind");
        id.number = node_str(&node, "number");
        id.appendix = node_str(&node, "appendix");
        id.part = node_str(&node, "part");
        return Ok(id);
    }
    Err(Error::InvalidHash {
        detail: format!("Unrecognized BIPM parse tree: {tree:?}"),
    })
}

/// `Builder#build_committee`.
fn build_committee(
    tree: &Tree,
    key: &str,
    form: &str,
    language: Option<&str>,
) -> Result<BipmIdentifier> {
    let node = node_of(tree, key);
    let mut id = BipmIdentifier::empty(BipmKind::CommitteeDocument);
    id.group = node_str(&node, "group").map(|group| normalize_group(&group));
    id.type_code =
        node_str(&node, "type_word").and_then(|word| type_word_to_code(&word).map(str::to_string));
    id.number = node_str(&node, "number");
    id.year = node_str(&node, "year").and_then(|year| year.parse::<i64>().ok());
    id.language = normalize_language(language.or(node_str(&node, "language").as_deref()));
    id.form = form.to_string();
    id.appendix = node_str(&node, "appendix");
    id.annex = node_str(&node, "annex");
    Ok(id)
}

/// `Builder#build_meeting`.
fn build_meeting(tree: &Tree, key: &str, language: Option<&str>) -> Result<BipmIdentifier> {
    let node = node_of(tree, key);
    let mut id = BipmIdentifier::empty(BipmKind::Meeting);
    id.group = node_str(&node, "group").map(|group| normalize_group(&group));
    id.number = node_str(&node, "number");
    id.year = node_str(&node, "year").and_then(|year| year.parse::<i64>().ok());
    id.language = normalize_language(language.or(node_str(&node, "language").as_deref()));
    Ok(id)
}

/// The nested branch node, flattened if it arrives as an array.
fn node_of(tree: &Tree, key: &str) -> Tree {
    match tree.get(key) {
        Some(Value::Object(fields)) => fields.clone(),
        Some(Value::Array(items)) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(fields) = item {
                    for (name, value) in fields {
                        merged.insert(name.clone(), value.clone());
                    }
                }
            }
            merged
        }
        _ => Tree::new(),
    }
}

/// A scalar string field of a node (`s()` in the pubid-ts delta: an empty
/// string is absent).
fn node_str(node: &Tree, key: &str) -> Option<String> {
    match node.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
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

#[cfg(test)]
mod tests {
    use super::{BipmIdentifier, BipmKind};
    use serde_json::json;

    fn parse(input: &str) -> BipmIdentifier {
        BipmIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_committee_documents() {
        let short = parse("CCTF REC 2 (2012)");
        assert_eq!(short.kind, BipmKind::CommitteeDocument);
        assert_eq!(short.group.as_deref(), Some("CCTF"));
        assert_eq!(short.type_code.as_deref(), Some("REC"));
        assert_eq!(short.year, Some(2012));
        assert_eq!(
            short.to_hash(),
            json!({
                "_type": "pubid:bipm:committee-document",
                "group": "CCTF",
                "type_code": "REC",
                "number": "2",
                "year": 2012,
            })
        );
        assert_eq!(short.to_human(), "CCTF REC 2 (2012)");
        assert_eq!(
            short.to_urn().as_deref(),
            Some("urn:bipm:v1:cctf:recommendation:2:2012")
        );

        // The long faces and the French body-prefixed canonical.
        let long_fr = parse("Action JCRB/10-1 (2003)");
        assert_eq!(long_fr.form, "long");
        assert_eq!(long_fr.language.as_deref(), Some("F"));
        assert_eq!(long_fr.to_human(), "Action JCRB/10-1 (2003)");
        let long_en = parse("CCL Recommendation 1 (2001)");
        assert_eq!(long_en.to_human(), "CCL Recommendation 1 (2001)");
        // The numberless statement.
        let bare = parse("CGPM DECL (1889)");
        assert_eq!(bare.number, None);
        assert_eq!(bare.to_human(), "CGPM DECL (1889)");
        assert_eq!(
            bare.to_urn().as_deref(),
            Some("urn:bipm:v1:cgpm:statement::1889")
        );
    }

    #[test]
    fn the_meetings_metrologia_and_brochure() {
        let meeting = parse("CGPM 17th Meeting (1983)");
        assert_eq!(meeting.kind, BipmKind::Meeting);
        assert_eq!(meeting.to_human(), "CGPM 17th Meeting (1983)");
        assert_eq!(
            meeting.to_urn().as_deref(),
            Some("urn:bipm:v1:cgpm:meeting:17:1983")
        );
        assert_eq!(
            parse("CCAUV 10<sup>e</sup> réunion (2015)").to_human(),
            "CCAUV 10<sup>e</sup> réunion (2015)"
        );

        let metrologia = parse("Metrologia 51 1 128");
        assert_eq!(metrologia.kind, BipmKind::MetrologiaArticle);
        assert_eq!(metrologia.volume(), Some(51));
        assert_eq!(metrologia.to_human(), "Metrologia 51 1 128");
        assert_eq!(
            metrologia.to_urn().as_deref(),
            Some("urn:bipm:v1:metrologia:51:1:128")
        );

        let brochure = parse("BIPM SI Brochure 9e v3.01 (2019/2024, E)");
        assert_eq!(brochure.kind, BipmKind::SiBrochure);
        assert_eq!(brochure.edition.as_deref(), Some("9e"));
        assert_eq!(brochure.version.as_deref(), Some("v3.01"));
        assert_eq!(brochure.years.as_deref(), Some("2019/2024"));
        assert_eq!(brochure.language.as_deref(), Some("E"));
        assert_eq!(
            brochure.to_urn().as_deref(),
            Some("urn:bipm:v1:bipm:si-brochure:9:3.01:2024")
        );
        assert_eq!(
            parse("BIPM SI Brochure 9e").to_urn().as_deref(),
            Some("urn:bipm:v1:bipm:si-brochure:9::")
        );
    }

    #[test]
    fn the_mep_and_the_guide_carry_no_urn() {
        let mep = parse("BIPM SI MEP A1 Appendix 2 Part 4.1");
        assert_eq!(mep.kind, BipmKind::Mep);
        assert_eq!(mep.number.as_deref(), Some("A1"));
        assert_eq!(mep.mep_code.as_deref(), Some("A1"));
        assert_eq!(mep.to_human(), "BIPM SI MEP A1 Appendix 2 Part 4.1");
        assert_eq!(mep.to_urn(), None);

        let guide = parse("BIPM CCEM-GD-RSI-1 Appendix 2 Part 4.2");
        assert_eq!(guide.kind, BipmKind::Guide);
        assert_eq!(guide.group.as_deref(), Some("CCEM"));
        assert_eq!(guide.guide_kind.as_deref(), Some("RSI"));
        assert_eq!(guide.to_human(), "BIPM CCEM-GD-RSI-1 Appendix 2 Part 4.2");
        assert_eq!(guide.to_urn(), None);
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "CCTF REC 2 (2012)",
            "CCTF REC 2 (2012, E)",
            "CGPM DECL (1889)",
            "CCL Recommendation 1 (2001)",
            "Action JCRB/10-1 (2003)",
            "CGPM 17th Meeting (1983)",
            "CCAUV 10<sup>e</sup> réunion (2015)",
            "Metrologia 51 1 128",
            "BIPM SI Brochure 9e v3.01 (2019/2024, E)",
            "BIPM SI Brochure 9e",
            "BIPM SI MEP A1 Appendix 2 Part 4.1",
            "BIPM CCEM-GD-RSI-1 Appendix 2 Part 4.2",
        ] {
            let id = parse(input);
            let rebuilt = BipmIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in ["", "nonsense", "ISO 9001:2015", "CIPM DECN A3"] {
            assert!(
                BipmIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn the_structured_identifier_subpart_maps_through_the_hash() {
        // The standoc bibdata `<subpart>` component is explicit on the
        // key_value mapping (pubid#960); parsed identifiers never set it.
        let parsed = parse("CIPM DECN 111-10-2");
        assert_eq!(parsed.subpart, None);
        assert!(parsed.to_hash().get("subpart").is_none());

        let hash = json!({
            "_type": "pubid:bipm:committee-document",
            "group": "BIPM",
            "number": "2-5-6",
            "appendix": "3",
            "annex": "4",
            "part": "5",
            "subpart": "6",
        });
        let id = BipmIdentifier::from_hash(&hash).expect("from_hash");
        assert_eq!(id.subpart.as_deref(), Some("6"));
        assert_eq!(id.to_hash(), hash);
    }
}
