//! The IEEE builder: the artifact's bound capture tree → an identifier.
//!
//! Port of pubid-ts `flavors/ieee/implementation.ts` (the mirror of the
//! gem's `lib/pubid/ieee/builder.rb` + `Identifier.parse`): the flat
//! capture wire's normalization prelude, the class dispatch, the
//! attribute extraction, the supplement/wrapper constructors and the
//! joint-development, SI/PSI, AIEE/IRE/NESC and copublished sub-builders.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::code::IeeeCode;
use super::draft::{draft_month_number, DraftSpec, IeeeDraft};
use super::model::{IeeeIdentifier, IeeeKind, IeeeRelationship};
use super::parse_single;
use super::stages::{locate_stage, IeeeTypedStage, SI_STAGES};

/// The builder tree: a nested object of capture values.
pub(super) type Tree = Map<String, Value>;

/// A failure the parse orchestration may retry (`ParseFailed`), or one it
/// must not (`RejectedOutright`).
#[derive(Debug)]
pub(super) enum IeeeFailure {
    /// A retryable failure.
    Failed(crate::error::Error),
    /// The reference rejects the line outright.
    Rejected(String),
}

impl From<crate::error::Error> for IeeeFailure {
    fn from(error: crate::error::Error) -> Self {
        IeeeFailure::Failed(error)
    }
}

impl From<IeeeFailure> for crate::error::Error {
    fn from(failure: IeeeFailure) -> Self {
        match failure {
            IeeeFailure::Failed(error) => error,
            IeeeFailure::Rejected(detail) => crate::error::Error::InvalidHash { detail },
        }
    }
}

pub(super) type IeeeResult<T> = Result<T, IeeeFailure>;

fn failed(detail: &str) -> IeeeFailure {
    IeeeFailure::Failed(crate::error::Error::InvalidHash {
        detail: detail.to_string(),
    })
}

/// `extractValue`: a capture's text (arrays join, blanks are absent).
pub(super) fn extract_value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Array(items) => {
            if items.is_empty() {
                return None;
            }
            let joined: String = items
                .iter()
                .map(|item| match item {
                    Value::String(text) => text.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                })
                .collect::<Vec<_>>()
                .join("");
            (!joined.trim().is_empty()).then(|| joined.trim().to_string())
        }
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Object(_) => None,
    }
}

/// The byte offsets where `needle` occurs, ASCII-case-insensitively.
fn ascii_ci_positions(haystack: &str, needle: &str) -> Vec<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || haystack.len() < needle.len() {
        return Vec::new();
    }
    (0..=haystack.len() - needle.len())
        .filter(|&index| {
            haystack[index..index + needle.len()]
                .iter()
                .zip(needle)
                .all(|(a, b)| a.eq_ignore_ascii_case(b))
        })
        .collect()
}

/// Whether `,<whitespace>+needle` occurs (the comma-before-month probe).
fn comma_precedes(haystack: &str, needle: &str) -> bool {
    ascii_ci_positions(haystack, needle)
        .into_iter()
        .any(|index| {
            let bytes = haystack.as_bytes();
            let mut position = index;
            let mut whitespace = 0usize;
            while position > 0 && bytes[position - 1].is_ascii_whitespace() {
                position -= 1;
                whitespace += 1;
            }
            whitespace > 0 && position > 0 && bytes[position - 1] == b','
        })
}

/// Whether `<whitespace>needle` occurs (the space-before-draft probe).
fn space_precedes(haystack: &str, needle: &str) -> bool {
    ascii_ci_positions(haystack, needle)
        .into_iter()
        .any(|index| index > 0 && haystack.as_bytes()[index - 1].is_ascii_whitespace())
}

/// `asHash`: an array of capture hashes folds into one (last key wins).
pub(super) fn as_hash(value: &Value) -> Tree {
    match value {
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

/// Whether the tree node carries a member (the grammar matched that
/// branch); a null member counts as absent.
pub(super) fn node_has(node: &Tree, key: &str) -> bool {
    !matches!(node.get(key), None | Some(Value::Null))
}

/// A member's capture text.
pub(super) fn node_str(node: &Tree, key: &str) -> Option<String> {
    node.get(key).and_then(extract_value)
}

/// The members of an array-valued capture (a single value wraps).
pub(super) fn node_list(node: &Tree, key: &str) -> Vec<Value> {
    match node.get(key) {
        Some(Value::Array(items)) => items.clone(),
        Some(Value::Null) | None => Vec::new(),
        Some(other) => vec![other.clone()],
    }
}

/// The artifact's bound map → the builder tree: strip the span wrappers,
/// fold a top-level capture array, drop the null-valued members.
pub(super) fn artifact_to_tree(bound: &Value) -> Tree {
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

/// The attributes the builder assembles before the class construction.
#[derive(Debug, Clone, Default)]
pub(super) struct Attrs {
    pub publisher: Option<String>,
    pub copublisher: Option<Vec<String>>,
    pub year: Option<String>,
    pub type_word: Option<String>,
    pub draft_status: Option<String>,
    pub draft: Option<String>,
    pub revision: Option<String>,
    pub rev_sep: Option<String>,
    pub rev_bare: bool,
    pub edition: Option<String>,
    pub month: Option<String>,
    pub day: Option<String>,
    pub redline: bool,
    /// The trademark mark (™ / ®) captured after the number.
    pub trademark: bool,
    pub month_glued: bool,
    pub edition_month: Option<String>,
    pub space_before_draft: bool,
    pub typed_stage: Option<IeeeTypedStage>,
    pub parenthetical_content: Option<String>,
    pub nickname: Option<String>,
    pub adoption: Option<String>,
    pub amendment_to: Option<String>,
    pub note: Option<String>,
    pub iso_identifier: Option<String>,
    pub revision_of: Option<String>,
    pub ashrae_number: Option<String>,
    pub ashrae_year: Option<String>,
    pub crossref: Option<String>,
    pub reaffirmed: Option<String>,
    pub interpretation: bool,
    pub relationships: Vec<IeeeRelationship>,
    pub number: Option<String>,
    pub prefix: Option<String>,
    pub parts: Vec<String>,
    pub separator: Option<String>,
    pub code_obj: Option<IeeeCode>,
    /// The code string as captured (`__code`): the project-draft strip
    /// reads it before the split.
    pub code_str: Option<String>,
    pub project_marker: bool,
    pub publishers: Option<Vec<String>>,
    pub lead_party: Option<String>,
    pub iso_stage: Option<String>,
    pub ieee_draft: Option<String>,
    pub date_separator: Option<String>,
    pub original_format: Option<String>,
    pub cor_number: Option<String>,
    pub cor_year: Option<String>,
    pub cor_month: Option<String>,
    pub amd_number: Option<String>,
    pub amd_year: Option<String>,
    pub conf_number: Option<String>,
    pub conf_year: Option<String>,
    pub int_year: Option<String>,
}

impl Attrs {
    /// Materialize the attributes into an identifier of `kind` (the class
    /// constructor's default fill).
    pub(super) fn into_identifier(self, kind: IeeeKind) -> IeeeIdentifier {
        let mut identifier = IeeeIdentifier::new(kind);
        if let Some(publisher) = self.publisher {
            identifier.publisher = publisher;
        }
        if let Some(copublisher) = self.copublisher {
            identifier.copublisher = copublisher;
        }
        identifier.year = self.year;
        if self.type_word.is_some() {
            identifier.type_word = self.type_word;
        }
        identifier.draft_status = self.draft_status;
        identifier.draft = self.draft;
        identifier.revision = self.revision;
        identifier.rev_sep = self.rev_sep;
        identifier.rev_bare = self.rev_bare;
        identifier.edition = self.edition;
        identifier.month = self.month;
        identifier.day = self.day;
        identifier.redline = self.redline;
        identifier.trademark = self.trademark;
        identifier.month_glued = self.month_glued;
        identifier.edition_month = self.edition_month;
        identifier.space_before_draft = self.space_before_draft;
        identifier.typed_stage = self.typed_stage;
        identifier.parenthetical_content = self.parenthetical_content;
        identifier.nickname = self.nickname;
        identifier.adoption = self.adoption;
        identifier.amendment_to = self.amendment_to;
        identifier.note = self.note;
        identifier.iso_identifier = self.iso_identifier;
        identifier.revision_of = self.revision_of;
        identifier.ashrae_number = self.ashrae_number;
        identifier.ashrae_year = self.ashrae_year;
        identifier.crossref = self.crossref;
        identifier.reaffirmed = self.reaffirmed;
        identifier.interpretation = self.interpretation;
        identifier.relationships = self.relationships;
        identifier.number = self.number;
        identifier.prefix = self.prefix;
        identifier.parts = self.parts;
        identifier.separator = self.separator;
        identifier.code_obj = self.code_obj;
        identifier.project_marker = self.project_marker;
        identifier.publishers = self.publishers;
        identifier.lead_party = self.lead_party;
        identifier.iso_stage = self.iso_stage;
        identifier.ieee_draft = self.ieee_draft;
        identifier.date_separator = self.date_separator;
        identifier.original_format = self.original_format;
        identifier
    }
}

/// The SI/PSI stages (not part of the shared registry).
fn si_stage(si_type: &str) -> Option<IeeeTypedStage> {
    SI_STAGES
        .iter()
        .find(|record| record.abbr.contains(&si_type))
        .map(IeeeTypedStage::from_record)
}

/// The builder over a normalized tree.
pub(super) struct IeeeBuilder {
    /// The input as spelled (before every normalization).
    pub original_input: String,
    /// The cleaned spelling the artifact parses (the gem's `parser_input`).
    pub parser_input: String,
}

impl IeeeBuilder {
    /// The class dispatch.
    pub(super) fn build(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let parsed = parsed.clone();
        if node_has(&parsed, "ieee_portion") && node_has(&parsed, "csa_portion") {
            return self.build_csa_dual_published(&parsed);
        }
        if node_has(&parsed, "s_number") {
            return self.build_s_designation(&parsed);
        }
        if node_has(&parsed, "first_aiee") && node_has(&parsed, "second_aiee") {
            return self.build_combined_aiee(&parsed);
        }
        if node_has(&parsed, "content") {
            return self.build_iec_ieee_copublished(&parsed);
        }
        if node_has(&parsed, "nesc") {
            let nesc = as_hash(&parsed["nesc"]);
            return self.build_nesc(&nesc);
        }
        if node_has(&parsed, "aiee") {
            let aiee = as_hash(&parsed["aiee"]);
            return self.build_aiee(&aiee);
        }
        if node_has(&parsed, "ire") {
            let ire = as_hash(&parsed["ire"]);
            return self.build_ire(&ire);
        }
        if node_has(&parsed, "si_type") {
            return self.build_si_psi(parsed.clone());
        }
        self.build_single_identifier(parsed, false)
    }

    // --- single identifier ---------------------------------------------------

    /// Deep-first collection of every `subpart` node under a raw
    /// `part_subpart_year` wrapper.
    fn collect_subparts(node: &Value, out: &mut Vec<Value>) {
        match node {
            Value::Object(object) => {
                for (key, value) in object {
                    if key == "subpart" {
                        out.push(value.clone());
                    } else {
                        Self::collect_subparts(value, out);
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    Self::collect_subparts(item, out);
                }
            }
            _ => {}
        }
    }

    /// The part/subpart/year captures ride the raw `part_subpart_year`
    /// wrapper: hoist the wrapper's part/year and deep-collect its
    /// interior subparts.
    fn unwrap_part_subpart_year(node: &mut Tree) {
        let Some(run) = node.get("part_subpart_year").cloned() else {
            return;
        };
        let nodes: Vec<Value> = match &run {
            Value::Array(items) => items.clone(),
            other => vec![other.clone()],
        };
        let mut flat = Tree::new();
        for item in &nodes {
            if let Value::Object(object) = item {
                for (key, value) in object {
                    flat.insert(key.clone(), value.clone());
                }
            }
        }
        if let Some(part) = flat.get("part") {
            node.insert("part".to_string(), part.clone());
        }
        if let Some(year) = flat.get("year") {
            node.insert("year".to_string(), year.clone());
        }
        if let Some(trademark) = flat.get("trademark") {
            node.insert("trademark".to_string(), trademark.clone());
        }
        if node.get("subpart").is_none() {
            let mut collected: Vec<Value> = Vec::new();
            Self::collect_subparts(&run, &mut collected);
            if !collected.is_empty() {
                node.insert("subpart".to_string(), Value::Array(collected));
            }
        }
    }

    /// The normalization prelude the reference runs before every dispatch
    /// (`normalizeParsedHash`).
    fn normalize_parsed_hash(&self, parsed: &mut Tree) {
        // The wasm bound map captures the optional rev_sep for every
        // printed boundary; the reference declines it on every numeric
        // revision spelling.
        if parsed.get("rev_sep").is_some() {
            let revision = node_str(parsed, "revision").unwrap_or_default();
            static DIGITS: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^[0-9]+$"));
            if DIGITS.is_match(&revision) {
                parsed.remove("rev_sep");
            }
        }
        // The bare top-level draft clause binds as draft_version_scalar.
        if parsed.get("draft_version").is_none() && parsed.get("draft_version_scalar").is_some() {
            let scalar = parsed
                .remove("draft_version_scalar")
                .expect("checked above");
            parsed.insert("draft_version".to_string(), scalar);
        }
        // The composite draft rule binds draft_version_composite inside the
        // draft elements.
        let mut draft = parsed.remove("draft");
        if let Some(draft_value) = &mut draft {
            match draft_value {
                Value::Array(items) => {
                    for item in items.iter_mut() {
                        rename_composite(item);
                    }
                }
                other => rename_composite(other),
            }
        }
        if let Some(draft_value) = draft {
            parsed.insert("draft".to_string(), draft_value);
        }
        Self::unwrap_part_subpart_year(parsed);

        // A revision element INSIDE the draft array is the draft rule's own
        // split artifact: the spine captured the same value; drop it.
        if let Some(Value::Array(items)) = parsed.get("draft") {
            if let Some(revision) = node_str(parsed, "revision") {
                let artifact = items.iter().any(|item| {
                    item.get("revision")
                        .and_then(extract_value)
                        .is_some_and(|value| value == revision)
                });
                if artifact {
                    parsed.remove("revision");
                }
            }
        }
        // A multi-segment draft version materializes as per-token nodes.
        if let Some(Value::Array(items)) = parsed.get("draft").cloned() {
            let elems: Vec<&Map<String, Value>> =
                items.iter().filter_map(Value::as_object).collect();
            if !elems.is_empty() && elems.iter().all(|elem| elem.get("draft_version").is_none()) {
                let has_date = elems.iter().any(|elem| {
                    elem.get("draft_date_month").is_some() || elem.get("draft_date_year").is_some()
                });
                if has_date {
                    let mut merged = Tree::new();
                    for elem in &elems {
                        if elem.get("draft_date_month").is_some()
                            || elem.get("draft_date_year").is_some()
                            || elem.get("draft_date_day").is_some()
                        {
                            for (key, value) in elem.iter() {
                                merged.insert(key.clone(), value.clone());
                            }
                        }
                    }
                    parsed.insert("draft".to_string(), Value::Object(merged));
                } else {
                    let joined: String = elems
                        .iter()
                        .flat_map(|elem| elem.values())
                        .map(|value| extract_value(value).unwrap_or_default())
                        .collect();
                    parsed.insert("draft".to_string(), Value::String(joined));
                }
            }
        }
        // The nested draft-version dash captures hoist to the element level.
        let original_draft = parsed.get("draft").cloned();
        let mut drafts: Vec<Tree> = match parsed.get("draft") {
            Some(Value::Array(items)) => items.iter().map(as_hash).collect(),
            Some(Value::Object(_)) => vec![as_hash(&parsed["draft"])],
            _ => Vec::new(),
        };
        let drafts_were_array = matches!(parsed.get("draft"), Some(Value::Array(_)));
        for draft in drafts.iter_mut() {
            let Some(version) =
                node_has(draft, "draft_version").then(|| draft["draft_version"].clone())
            else {
                continue;
            };
            let Value::Object(version_map) = version else {
                continue;
            };
            let dash_year = version_map
                .get("draft_version_dash_year")
                .or_else(|| version_map.get("dash_year"))
                .cloned();
            if let Some(dash_year) = dash_year {
                draft.insert("dash_year".to_string(), dash_year);
            }
            let dash_month = version_map
                .get("draft_version_dash_month")
                .or_else(|| version_map.get("dash_month"))
                .cloned();
            if let Some(dash_month) = dash_month {
                draft.insert("dash_month".to_string(), dash_month);
            }
            draft.remove("draft_version");
        }
        // The dash host: the top-level spine, else a draft element carrying
        // its own dash date.
        let top_dash = node_has(parsed, "dash_year");
        let mut dash_index: Option<usize> = None;
        if !top_dash {
            for (index, draft) in drafts.iter().enumerate() {
                if node_has(draft, "draft_date_dash_year") || node_has(draft, "dash_year") {
                    dash_index = Some(index);
                    break;
                }
            }
        }
        let has_dash = top_dash || dash_index.is_some();
        // A numeric month trailing a draft is the draft's own date: it
        // embeds in the designator.
        if !has_dash && node_has(parsed, "draft") {
            let month = node_str(parsed, "month").or_else(|| node_str(parsed, "trailing_month"));
            let year = node_str(parsed, "year").or_else(|| node_str(parsed, "trailing_year"));
            static NUMERIC_MONTH: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{1,2}$"));
            if let (Some(month), Some(year)) = (month, year) {
                if NUMERIC_MONTH.is_match(&month) {
                    if let Some(host) = drafts
                        .iter()
                        .position(|draft| draft.get("draft_version").is_some())
                    {
                        let joined = joined_version(&drafts[host]["draft_version"]);
                        let embedded = [Some(joined), Some(year), Some(month)]
                            .into_iter()
                            .flatten()
                            .filter(|segment| !segment.is_empty())
                            .collect::<Vec<_>>()
                            .join("-");
                        drafts[host].insert("draft_version".to_string(), Value::String(embedded));
                        drop_joined_draft_segments(&mut drafts, host);
                        for key in ["month", "year", "trailing_month", "trailing_year"] {
                            parsed.remove(key);
                        }
                    }
                }
            }
        }
        if has_dash {
            let joined: String = drafts
                .iter()
                .filter_map(|draft| draft.get("draft_version"))
                .map(joined_version)
                .collect();
            let (dash_year, dash_month) = if top_dash {
                (
                    node_str(parsed, "dash_year"),
                    node_str(parsed, "dash_month"),
                )
            } else {
                let draft = &drafts[dash_index.expect("checked above")];
                (
                    node_str(draft, "dash_year")
                        .or_else(|| node_str(draft, "draft_date_dash_year")),
                    node_str(draft, "dash_month")
                        .or_else(|| node_str(draft, "draft_date_dash_month")),
                )
            };
            let clear_dash = |parsed: &mut Tree, drafts: &mut [Tree]| {
                if top_dash {
                    for key in ["dash_year", "dash_month"] {
                        parsed.remove(key);
                    }
                } else if let Some(index) = dash_index {
                    for key in [
                        "dash_year",
                        "dash_month",
                        "draft_date_dash_year",
                        "draft_date_dash_month",
                    ] {
                        drafts[index].remove(key);
                    }
                }
            };
            let embed = |drafts: &mut Vec<Tree>| -> bool {
                let Some(host) = drafts
                    .iter()
                    .position(|draft| draft.get("draft_version").is_some())
                else {
                    return false;
                };
                let joined: String = drafts
                    .iter()
                    .filter_map(|draft| draft.get("draft_version"))
                    .map(joined_version)
                    .collect();
                let embedded = [Some(joined), dash_year.clone(), dash_month.clone()]
                    .into_iter()
                    .flatten()
                    .filter(|segment| !segment.is_empty())
                    .collect::<Vec<_>>()
                    .join("-");
                drafts[host].insert("draft_version".to_string(), Value::String(embedded));
                drop_joined_draft_segments(drafts, host);
                true
            };
            let bare_joint_draft = node_has(parsed, "joint_publishers")
                && parsed.get("part").is_none()
                && parsed.get("iso_stage").is_none()
                && drafts
                    .iter()
                    .any(|draft| draft.get("draft_version").is_some());
            let dash_led = joined.starts_with('-');
            if bare_joint_draft && dash_led {
                if let Some(dash_year) = &dash_year {
                    parsed.insert(
                        "part".to_string(),
                        Value::Object(
                            [("value".to_string(), Value::String(dash_year.clone()))]
                                .into_iter()
                                .collect(),
                        ),
                    );
                }
            } else if dash_month.is_some() && embed(&mut drafts) {
                clear_dash(parsed, &mut drafts);
            } else if (dash_month.is_some() || dash_led) && parsed.get("year").is_none() {
                if let Some(dash_year) = &dash_year {
                    parsed.insert("year".to_string(), Value::String(dash_year.clone()));
                }
                if let Some(dash_month) = &dash_month {
                    parsed.insert("month".to_string(), Value::String(dash_month.clone()));
                }
            } else if embed(&mut drafts) {
                clear_dash(parsed, &mut drafts);
                if node_str(parsed, "year").as_deref() == dash_year.as_deref() {
                    parsed.remove("year");
                }
            } else {
                if let Some(dash_year) = &dash_year {
                    parsed.insert("year".to_string(), Value::String(dash_year.clone()));
                }
                if let Some(dash_month) = &dash_month {
                    parsed.insert("month".to_string(), Value::String(dash_month.clone()));
                }
            }
        }
        // Write the draft elements back in the shape the later reads expect.
        if drafts_were_array {
            let mut out: Vec<Value> = Vec::new();
            let mut object_index = 0usize;
            for item in original_draft
                .expect("an array draft was captured")
                .as_array()
                .into_iter()
                .flatten()
            {
                if item.is_object() {
                    out.push(Value::Object(
                        drafts.get(object_index).cloned().unwrap_or_default(),
                    ));
                    object_index += 1;
                } else {
                    out.push(item.clone());
                }
            }
            parsed.insert("draft".to_string(), Value::Array(out));
        } else if let [single] = drafts.as_slice() {
            let single = single.clone();
            parsed.insert("draft".to_string(), Value::Object(single));
        }
    }

    /// The standard / supplement / joint construction.
    pub(super) fn build_single_identifier(
        &self,
        mut parsed: Tree,
        building_secondary: bool,
    ) -> IeeeResult<IeeeIdentifier> {
        self.normalize_parsed_hash(&mut parsed);

        if !building_secondary
            && node_has(&parsed, "primary_identifier")
            && (node_has(&parsed, "secondary_crossref") || node_has(&parsed, "secondary_joint"))
        {
            return self.build_multi_numbered(&parsed);
        }
        if node_has(&parsed, "base") && node_has(&parsed, "cor_number") {
            return self.build_corrigendum_supplement(&parsed);
        }
        // A corrigendum capture that is a bare STRING matched the marker
        // without its ordinal: never a valid complete parse.
        if let Some(Value::String(_)) = parsed.get("corrigendum") {
            return Err(failed("corrigendum marker without ordinal"));
        }
        if node_has(&parsed, "corrigendum") && parsed.get("base").is_none() {
            let cor = as_hash(&parsed["corrigendum"]);
            if cor.get("cor_number").is_none() && cor.get("cor_year").is_none() {
                return Err(failed("corrigendum marker without ordinal"));
            }
            return self.build_flat_corrigendum(&parsed);
        }
        if node_has(&parsed, "base") && node_has(&parsed, "amd_number") {
            return self.build_amendment_supplement(&parsed);
        }
        if node_has(&parsed, "amendment") && parsed.get("base").is_none() {
            return self.build_flat_amendment(&parsed);
        }
        if node_has(&parsed, "base")
            && (node_has(&parsed, "int_year") || node_has(&parsed, "interpretation"))
        {
            return self.build_interpretation_supplement(&parsed);
        }
        if node_has(&parsed, "interpretation") && parsed.get("base").is_none() {
            return self.build_flat_interpretation(&parsed);
        }
        if node_has(&parsed, "base") && node_has(&parsed, "conf_number") {
            return self.build_conformance_supplement(&parsed);
        }
        if node_has(&parsed, "joint_publishers") || node_has(&parsed, "iso_stage") {
            return self.build_joint_development(parsed);
        }
        // The ORDINAL-LESS D= designator on a multi-publisher row is the
        // joint compound form.
        if node_has(&parsed, "draft_iso_stage") {
            let draft_hash = parsed.get("draft").map(as_hash);
            let has_ordinal = node_str(&parsed, "draft_version").is_some()
                || draft_hash
                    .as_ref()
                    .and_then(|draft| node_str(draft, "draft_version"))
                    .is_some();
            if !has_ordinal {
                let copubs = if node_has(&parsed, "publishers") {
                    let pub_data = as_hash(&parsed["publishers"]);
                    node_list(&pub_data, "copublishers")
                } else {
                    Vec::new()
                };
                if !copubs.is_empty() {
                    return self.build_joint_development(parsed);
                }
            }
        }

        let mut attributes = self.extract_attributes(&mut parsed);
        if node_has(&parsed, "relationship_type") || node_has(&parsed, "relationship_clause") {
            attributes.relationships = self.build_relationships(&parsed);
        }
        let kind = determine_identifier_class(&attributes);
        // ProjectDraftIdentifier#initialize strips the leading P off the
        // code string (the project marker lives in the stage).
        if kind == IeeeKind::ProjectDraftIdentifier {
            if let Some(code_str) = attributes.code_str.clone() {
                if let Some(stripped) = code_str.strip_prefix('P') {
                    if let Some(code) = IeeeCode::parse(stripped) {
                        attributes.prefix = None;
                        attributes.parts = Vec::new();
                        attributes.separator = None;
                        attributes.number = Some(code.number.clone());
                        if let Some(prefix) = &code.prefix {
                            attributes.prefix = Some(prefix.clone());
                        }
                        if !code.parts.is_empty() {
                            attributes.parts = code.parts.clone();
                        }
                        if let Some(separator) = &code.original_separator {
                            attributes.separator = Some(separator.clone());
                        }
                        attributes.code_obj = Some(code);
                        // P = project: the marker is identity-bearing.
                        attributes.project_marker = true;
                    }
                }
            }
        }
        rename_supplement_keys(&mut attributes);
        Ok(attributes.into_identifier(kind))
    }

    /// `extract_attributes`: the flat captures → the attribute bag.
    fn extract_attributes(&self, parsed: &mut Tree) -> Attrs {
        let mut attributes = Attrs::default();

        if node_has(parsed, "publishers") {
            let pub_data = as_hash(&parsed["publishers"]);
            attributes.publisher = node_str(&pub_data, "publisher");
            if node_has(&pub_data, "copublishers") {
                let copublishers: Vec<String> = node_list(&pub_data, "copublishers")
                    .iter()
                    .filter_map(|cp| node_str(&as_hash(cp), "copublisher"))
                    .flat_map(|copublisher| {
                        copublisher
                            .strip_prefix('/')
                            .unwrap_or(&copublisher)
                            .split('/')
                            .map(str::to_string)
                            .collect::<Vec<_>>()
                    })
                    .filter(|copublisher| !copublisher.is_empty())
                    .collect();
                attributes.copublisher = Some(copublishers);
            }
        } else if node_has(parsed, "publisher") {
            attributes.publisher = node_str(parsed, "publisher");
        }

        let mut code_parts: Vec<String> = Vec::new();
        if let Some(part) = node_str(parsed, "part") {
            code_parts.push(part);
        }
        for subpart in node_list(parsed, "subpart") {
            if let Some(value) = extract_value(&subpart) {
                code_parts.push(value);
            }
        }
        let mut code_str = node_str(parsed, "number");
        let mut type_value = node_str(parsed, "type");
        let draft_status_value = node_str(parsed, "draft_status");

        static IEEE_P: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"IEEE\s+P"));
        static PARENTHETICAL: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"\([^)]*\)"));
        static ANSI_P: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"ANSI\s+P"));
        // A parenthetical names another document ("… (IEEE P802.3bb)/Cor. 1"),
        // not this identifier's project marker, so it is not consulted
        // (pubid#963). The parser sees the cleaned spelling.
        if type_value.is_none()
            && !self.parser_input.is_empty()
            && IEEE_P.is_match(&PARENTHETICAL.replace_all(&self.parser_input, ""))
        {
            type_value = Some("P".to_string());
        }
        if type_value.is_none()
            && !self.original_input.is_empty()
            && ANSI_P.is_match(&self.original_input)
        {
            type_value = Some("P".to_string());
            // The P is identity on a non-IEEE-led publisher too.
            attributes.project_marker = true;
        }

        if let Some(code) = &code_str {
            if code.starts_with('P') && self.original_input.contains("/CSA") {
                let has_csa_copub = if node_has(parsed, "publishers") {
                    let pub_data = as_hash(&parsed["publishers"]);
                    node_list(&pub_data, "copublishers").iter().any(|cp| {
                        node_str(&as_hash(cp), "copublisher")
                            .is_some_and(|copublisher| copublisher.contains("CSA"))
                    })
                } else {
                    self.original_input.contains("/CSA")
                };
                if has_csa_copub {
                    code_str = Some(code.strip_prefix('P').unwrap_or(code).to_string());
                }
            }
        }

        if let Some(code) = &code_str {
            if !code_parts.is_empty() {
                // Captures carry their own separator when present; join
                // verbatim.
                code_str = Some(format!("{code}{}", code_parts.join("")));
            }
        }

        if let Some(code) = code_str.clone() {
            if parsed.get("year").is_none() && code_parts.is_empty() {
                static TRAILING_YEAR: LazyLock<Regex> =
                    LazyLock::new(|| crate::regex_cache::cached_regex(r"^(.+)-(\d{4})$"));
                if let Some(caps) = TRAILING_YEAR.captures(&code) {
                    let potential_year = caps
                        .get(2)
                        .and_then(|m| m.as_str().parse::<i64>().ok())
                        .unwrap_or_default();
                    if (1884..=2099).contains(&potential_year) {
                        code_str = caps.get(1).map(|m| m.as_str().to_string());
                        if let Some(year) = caps.get(2) {
                            parsed.insert(
                                "year".to_string(),
                                Value::String(year.as_str().to_string()),
                            );
                        }
                    }
                }
            }
        }

        attributes.code_str = code_str.clone();
        let code_obj = code_str.as_deref().and_then(IeeeCode::parse);
        if let Some(code) = &code_obj {
            attributes.code_obj = Some(code.clone());
            attributes.number = Some(code.number.clone());
            if let Some(prefix) = &code.prefix {
                attributes.prefix = Some(prefix.clone());
            }
            if !code.parts.is_empty() {
                attributes.parts = code.parts.clone();
            }
            if let Some(separator) = &code.original_separator {
                attributes.separator = Some(separator.clone());
            }
        }

        if node_has(parsed, "year") {
            attributes.year = node_str(parsed, "year");
        } else if node_has(parsed, "edition_year") {
            attributes.year = node_str(parsed, "edition_year");
        } else if node_has(parsed, "trailing_year") {
            attributes.year = node_str(parsed, "trailing_year");
            if node_has(parsed, "trailing_month") {
                attributes.month = node_str(parsed, "trailing_month");
            }
        }

        if node_has(parsed, "edition_month") {
            attributes.edition_month = node_str(parsed, "edition_month");
        }

        // The historical "No"-prefixed spellings are plain standards; AIEE
        // keeps its No.
        static NO_TYPE: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"^No\.?$"));
        static IEEE_HEAD: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s"));
        if let Some(type_text) = &type_value {
            if NO_TYPE.is_match(type_text) && IEEE_HEAD.is_match(&self.original_input) {
                type_value = Some("Std".to_string());
            }
        }
        // The canonical type word is the short form; a DRAFT type word never
        // reaches the wire.
        if type_value.as_deref() == Some("Standard") {
            type_value = Some("Std".to_string());
        }
        if let Some(type_text) = &type_value {
            if !type_text.starts_with("Draft") {
                attributes.type_word = Some(type_text.clone());
            }
        }

        let typed_stage_abbr = self.determine_stage_abbr(type_value.as_deref(), parsed);
        if let Some(abbr) = typed_stage_abbr {
            if let Some(record) = locate_stage(&abbr) {
                attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
            }
        }

        attributes.draft_status = draft_status_value;
        for key in ["edition", "revision", "rev_sep"] {
            if let Some(value) = node_str(parsed, key) {
                match key {
                    "edition" => attributes.edition = Some(value),
                    "revision" => attributes.revision = Some(value),
                    "rev_sep" => attributes.rev_sep = Some(value),
                    _ => {}
                }
            }
        }
        if node_has(parsed, "rev_bare") {
            attributes.rev_bare = true;
        }
        if attributes.edition_month.is_none() {
            if let Some(month) = node_str(parsed, "month") {
                attributes.month = Some(month);
            }
        }
        if let Some(day) = node_str(parsed, "day") {
            attributes.day = Some(day);
        }

        self.handle_draft(parsed, &mut attributes);
        self.fold_draft_date_tail(&mut attributes);
        // The bare-IEEE fdraft clause: a slash-led stage word after the
        // code rides the D= designator with the IEEE date convention.
        if node_has(parsed, "fdraft") {
            let fdraft = as_hash(&parsed["fdraft"]);
            if let Some(fd_stage) = node_str(&fdraft, "fdraft_stage") {
                let fd_year =
                    node_str(&fdraft, "fdraft_year").or_else(|| node_str(&fdraft, "year"));
                let fd_month =
                    node_str(&fdraft, "fdraft_month").or_else(|| node_str(&fdraft, "month"));
                let mut date = String::new();
                if let Some(fd_year) = &fd_year {
                    date = format!("-{fd_year}");
                    if let Some(fd_month) = fd_month.as_deref() {
                        let month_num = draft_month_number(fd_month.trim_end_matches('.'));
                        if let Some(month_num) = month_num {
                            date.push_str(&format!("{month_num:0>2}"));
                        }
                    }
                }
                // The designation has no publishers group: IEEE is the
                // sole publisher of the D= designator face.
                if attributes.publishers.is_none() {
                    attributes.publishers = Some(vec![attributes
                        .publisher
                        .clone()
                        .unwrap_or_else(|| "IEEE".to_string())]);
                }
                attributes.ieee_draft = Some(format!("D={fd_stage}{date}"));
                if let Some(record) = locate_stage(&fd_stage) {
                    attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
                }
            }
        }
        self.apply_default_draft_version(&mut attributes, type_value.as_deref());
        handle_keyed_hash(
            parsed,
            "corrigendum",
            &mut attributes,
            "cor_number",
            "cor_year",
        );
        handle_keyed_hash(
            parsed,
            "amendment",
            &mut attributes,
            "amd_number",
            "amd_year",
        );
        handle_keyed_hash(
            parsed,
            "conformance",
            &mut attributes,
            "conf_number",
            "conf_year",
        );
        handle_ashrae_copub(parsed, &mut attributes);
        handle_ieee_crossref(parsed, &mut attributes);
        handle_reaffirmed(parsed, &mut attributes);
        handle_parameters(parsed, &mut attributes);

        if let Some(nickname) = node_str(parsed, "nickname") {
            attributes.nickname = Some(nickname);
        }
        if node_has(parsed, "interpretation") {
            attributes.interpretation = true;
        }
        if node_has(parsed, "redline") {
            attributes.redline = true;
        }
        // Trademark mark (™ / ®) captured after the number.
        if node_has(parsed, "trademark") {
            attributes.trademark = true;
        }
        // Glued identity year-month provenance: the input tail is the glued
        // "-YYYY-MM" on a draft-free, revision-free identity. The trademark
        // mark is not part of the date spelling, so read the input with it
        // removed.
        static GLUED_TAIL: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"-\d{4}-\d{2}$"));
        let original_no_mark: String = self
            .original_input
            .chars()
            .filter(|ch| *ch != '™' && *ch != '®')
            .collect();
        if attributes.month.is_some()
            && attributes.year.is_some()
            && attributes.draft.is_none()
            && attributes.revision.is_none()
            && GLUED_TAIL.is_match(&original_no_mark)
        {
            attributes.month_glued = true;
        }

        attributes
    }

    /// `determineStageAbbr`: the typed stage the spelled type and draft
    /// classify to.
    fn determine_stage_abbr(&self, type_value: Option<&str>, parsed: &Tree) -> Option<String> {
        // An explicit joint stage on the draft IS the stage.
        let mut draft_version_present = false;
        if let Some(draft_value) = parsed.get("draft") {
            let draft_data = as_hash(draft_value);
            let is_object =
                matches!(draft_value, Value::Object(_)) || matches!(draft_value, Value::Array(_));
            if !is_object {
                // A verbatim draft designator string is a version in itself.
                draft_version_present = true;
            }
            if let Some(stage) = node_str(&draft_data, "draft_iso_stage") {
                // The doubled-D alias carries its own draft marker.
                if let Some(rest) = stage.strip_prefix('D') {
                    if ["PWI", "NP", "WD", "CD", "CDV", "DIS", "FDIS"].contains(&rest) {
                        return Some(rest.to_string());
                    }
                }
                return Some(stage);
            }
            if let Some(version_value) = draft_data.get("draft_version") {
                draft_version_present = true;
                let version = joined_version(version_value);
                if !version.is_empty() {
                    // A draft version that IS an ISO stage token takes that
                    // stage on a plain IEEE document.
                    let joint = if node_has(parsed, "publishers") {
                        let pubs = as_hash(&parsed["publishers"]);
                        !node_list(&pubs, "copublishers").is_empty()
                    } else {
                        false
                    };
                    static STAGE_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
                        crate::regex_cache::cached_regex(r"^(FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)\d*$")
                    });
                    if !joint {
                        if let Some(caps) = STAGE_TOKEN.captures(&version) {
                            return caps.get(1).map(|m| m.as_str().to_string());
                        }
                    }
                    // The hyphenated "/D-2" spelling captures the dash inside
                    // draft_version; the stage registry keys on "D2".
                    static LEADING_DASH: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"^-"));
                    static TRAILING_DATE: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"-\d{4}(-\d{2})?$"));
                    let draft_abbr = format!(
                        "D{}",
                        TRAILING_DATE.replace(&LEADING_DASH.replace(&version, ""), "")
                    );
                    if let Some(stage) = locate_stage(&draft_abbr) {
                        if stage.abbr.contains(&draft_abbr.as_str()) {
                            return Some(draft_abbr);
                        }
                    }
                }
            }
        }

        if let Some(type_value) = type_value {
            if type_value.starts_with('P') {
                return Some("P".to_string());
            }
            if type_value == "Std" {
                return Some("Std".to_string());
            }
            if type_value == "Draft Std"
                && !draft_version_present
                && parsed.get("digit_draft").is_none()
            {
                return Some("D1".to_string());
            }
            static NO_TYPE: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^No\.?$"));
            if NO_TYPE.is_match(type_value) {
                return Some(type_value.to_string());
            }
        }
        Some("Std".to_string())
    }

    /// `handleDraft`: the draft clause → the draft designator string.
    fn handle_draft(&self, parsed: &Tree, attributes: &mut Attrs) {
        let draft_data = parsed
            .get("draft")
            .or_else(|| parsed.get("digit_draft"))
            .cloned();
        let Some(draft_data) = draft_data else {
            return;
        };
        let mut draft_data = draft_data;
        if let Value::Array(items) = &draft_data {
            let hashes: Vec<Tree> = items.iter().map(as_hash).collect();
            let versions: Vec<Value> = hashes
                .iter()
                .filter_map(|hash| hash.get("draft_version").cloned())
                .collect();
            let mut merged = Tree::new();
            for hash in &hashes {
                for (key, value) in hash {
                    merged.insert(key.clone(), value.clone());
                }
            }
            if !versions.is_empty() {
                merged.insert("draft_version".to_string(), Value::Array(versions));
            }
            draft_data = Value::Object(merged);
        }

        let mut version: Option<String> = None;
        let revision: Option<String> = None;
        let mut iso_stage: Option<String> = None;
        let mut iso_iteration: Option<String> = None;
        let mut month: Option<String> = None;
        let mut year: Option<String> = None;
        let mut day: Option<String> = None;
        let mut comma_before_month = false;

        if let Value::Object(draft_map) = &draft_data {
            if let Some(draft_version) = draft_map.get("draft_version") {
                version = Some(joined_version(draft_version));
                // The designator normalization: a leading hyphen drops, and a
                // three-digit-plus zero-padded designator sheds its zero.
                if let Some(text) = &version {
                    static LEADING_DASH: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"^-"));
                    static ZERO_PADDED: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"^0(\d+\.\d)"));
                    let stripped = LEADING_DASH.replace(text, "").into_owned();
                    version = Some(ZERO_PADDED.replace(&stripped, "$1").into_owned());
                }
            }
            if let (Some(_), Some(_)) = (draft_map.get("revision"), version.as_ref()) {
                if let Some(tail) = node_str(&draft_map_of(&draft_data), "revision") {
                    let tail = tail.strip_prefix('.').unwrap_or(&tail).to_string();
                    if !tail.is_empty() {
                        version = Some(format!("{}.{tail}", version.unwrap_or_default()));
                    }
                }
            }
            iso_stage = draft_map.get("draft_iso_stage").and_then(extract_value);
            iso_iteration = draft_map.get("draft_iso_iteration").and_then(extract_value);
            let month_slice = draft_map
                .get("draft_date_month")
                .or_else(|| draft_map.get("month"));
            month = month_slice.and_then(extract_value);
            let year_slice = draft_map
                .get("draft_date_year")
                .or_else(|| draft_map.get("year"));
            year = year_slice.and_then(extract_value);
            let day_slice = draft_map
                .get("draft_date_day")
                .or_else(|| draft_map.get("day"));
            day = day_slice.and_then(extract_value);
            if let Some(text) = version.clone() {
                // The stage iteration rides glued onto the word.
                static STAGE_DATE: LazyLock<Regex> = LazyLock::new(|| {
                    crate::regex_cache::cached_regex(
                        r"^(FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)(\d+)?(?:-([A-Za-z]+)(\d{4}))?$",
                    )
                });
                if let Some(caps) = STAGE_DATE.captures(&text) {
                    let stage = caps
                        .get(1)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_default();
                    let iteration = caps.get(2).map(|m| m.as_str().to_string());
                    iso_stage = Some(format!("{stage}{}", iteration.unwrap_or_default()));
                    if let Some(month_name) = caps.get(3).map(|m| m.as_str()) {
                        if draft_month_number(month_name).is_some() {
                            month = Some(month_name.to_string());
                        }
                        year = caps.get(4).map(|m| m.as_str().to_string());
                    }
                    version = None;
                }
            }
            // The apostrophe-year catalogue convention: a 2-digit year expands
            // with the <30 pivot.
            if let Some(year_text) = &year {
                static TWO_DIGITS: LazyLock<Regex> =
                    LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{2}$"));
                if TWO_DIGITS.is_match(year_text) {
                    let value: i64 = year_text.parse().unwrap_or_default();
                    year = Some(format!("{}{year_text}", if value < 30 { 20 } else { 19 }));
                }
            }
            if let Some(month) = &month {
                comma_before_month = comma_precedes(&self.original_input, month);
            }
            if let Some(text) = &version {
                if space_precedes(&self.original_input, &format!("/D{text}")) {
                    attributes.space_before_draft = true;
                }
            }
        } else {
            // A degraded wire leaf carries the whole draft clause verbatim.
            if let Some(text) = extract_value(&draft_data) {
                if let Some(reparsed) = IeeeDraft::parse(&text) {
                    attributes.draft = Some(reparsed.render());
                    return;
                }
            }
        }

        // A REV-carrying draft embeds its print date into the designator with
        // the month canonicalized numeric.
        if (attributes.revision.is_some()
            || attributes.rev_bare
            || attributes.cor_number.is_some()
            || attributes.cor_year.is_some())
            && month.is_some()
            && year.is_some()
            && version.is_some()
        {
            let month_number = month
                .as_deref()
                .map(|m| m.trim_end_matches('.'))
                .and_then(draft_month_number);
            if let Some(month_number) = month_number {
                version = Some(format!(
                    "{}-{}-{month_number:0>2}",
                    version.unwrap_or_default(),
                    year.unwrap_or_default()
                ));
                month = None;
                year = None;
                day = None;
            }
        }

        if version.is_some() || iso_stage.is_some() {
            let draft = IeeeDraft::from_spec(DraftSpec {
                version: version.unwrap_or_default(),
                revision,
                iso_stage,
                iso_iteration,
                month,
                year,
                day,
                comma_before_month: Some(comma_before_month),
            });
            attributes.draft = Some(draft.render());
        }
    }

    /// A draft-date that routed to the identity slots folds onto the draft
    /// designator.
    fn fold_draft_date_tail(&self, attributes: &mut Attrs) {
        static DRAFT_HEAD: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"^/D[^ =,]+$"));
        let (Some(month), Some(year), Some(draft)) = (
            attributes.month.clone(),
            attributes.year.clone(),
            attributes.draft.clone(),
        ) else {
            return;
        };
        if !DRAFT_HEAD.is_match(&draft) {
            return;
        }
        let draft_num = draft[2..].to_string();
        if attributes.revision.is_some() || attributes.rev_bare {
            let Some(month_num) = draft_month_number(month.trim_end_matches('.')) else {
                return;
            };
            attributes.draft = Some(
                IeeeDraft::from_spec(DraftSpec {
                    version: format!("{draft_num}-{year}-{month_num:0>2}"),
                    ..DraftSpec::default()
                })
                .render(),
            );
        } else {
            let comma_face = comma_precedes(&self.original_input, &month);
            let reparsed = IeeeDraft::parse(&format!(
                "{draft_num}{}{month} {year}",
                if comma_face { ", " } else { " " }
            ));
            let Some(reparsed) = reparsed else {
                return;
            };
            attributes.draft = Some(reparsed.render());
        }
        attributes.month = None;
        attributes.year = None;
    }

    /// The fabricated `D1` of a version-less `Draft Std`.
    fn apply_default_draft_version(&self, attributes: &mut Attrs, type_value: Option<&str>) {
        if attributes.draft.is_some() {
            return;
        }
        if type_value != Some("Draft Std") {
            return;
        }
        attributes.draft = Some(match &attributes.year {
            None => "D1".to_string(),
            Some(year) => format!("D1, {year}"),
        });
    }

    // --- supplements and wrappers --------------------------------------------

    /// The base designator string a `base` wrapper re-parses through.
    fn reconstruct_base_string(&self, base: &Tree) -> String {
        let mut base = base.clone();
        Self::unwrap_part_subpart_year(&mut base);
        let mut base_parts: Vec<String> = Vec::new();
        if node_has(&base, "publishers") {
            let pub_data = as_hash(&base["publishers"]);
            let mut publisher_str = node_str(&pub_data, "publisher").unwrap_or_default();
            if node_has(&pub_data, "copublishers") {
                let copub_strs: Vec<String> = node_list(&pub_data, "copublishers")
                    .iter()
                    .filter_map(|cp| node_str(&as_hash(cp), "copublisher"))
                    .collect();
                if !copub_strs.is_empty() {
                    publisher_str.push_str(&format!("/{}", copub_strs.join("/")));
                }
            }
            base_parts.push(publisher_str);
        }
        if node_has(&base, "type") {
            base_parts.push(node_str(&base, "type").unwrap_or_default());
        }
        let mut number_str = node_str(&base, "number").unwrap_or_default();
        let base_sep = node_str(&base, "part_sep").unwrap_or_else(|| ".".to_string());
        static LEADING_SEP: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"^[._-]"));
        if let Some(part) = node_str(&base, "part") {
            number_str.push_str(&if LEADING_SEP.is_match(&part) {
                part
            } else {
                format!("{base_sep}{part}")
            });
        }
        for subpart in node_list(&base, "subpart") {
            if let Some(value) = extract_value(&subpart) {
                number_str.push_str(&if LEADING_SEP.is_match(&value) {
                    value
                } else {
                    format!("{base_sep}{value}")
                });
            }
        }
        // The trademark mark the base printed after its number
        // ("IEEE Std 802.16®-2004/Cor. 1-2005"): the re-parsed base carries
        // `trademark: true` again.
        if let Some(trademark) = node_str(&base, "trademark") {
            number_str.push_str(&trademark);
        }
        if let Some(year) = node_str(&base, "year") {
            number_str.push_str(&format!("-{year}"));
        }
        base_parts.push(number_str);
        base_parts.join(" ")
    }

    fn build_corrigendum_supplement(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let base = parse_single(&self.reconstruct_base_string(&as_hash(&parsed["base"])))?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::Corrigendum);
        identifier.base = Some(Box::new(base));
        identifier.number = node_str(parsed, "cor_number");
        identifier.year = node_str(parsed, "cor_year");
        identifier.month = node_str(parsed, "cor_month");
        Ok(identifier)
    }

    fn build_flat_corrigendum(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let cor_data = as_hash(&parsed["corrigendum"]);
        let number = node_str(&cor_data, "cor_number");
        let year = node_str(&cor_data, "cor_year");
        let month = node_str(&cor_data, "cor_month");
        let mut base_hash = parsed.clone();
        base_hash.remove("corrigendum");
        let base = self.build_single_identifier(base_hash, false)?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::Corrigendum);
        identifier.base = Some(Box::new(base));
        identifier.number = number;
        identifier.year = year;
        identifier.month = month;
        Ok(identifier)
    }

    fn build_flat_amendment(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let amd_data = as_hash(&parsed["amendment"]);
        let number = node_str(&amd_data, "amd_number");
        let year = node_str(&amd_data, "amd_year");
        let mut base_hash = parsed.clone();
        base_hash.remove("amendment");
        let base = self.build_single_identifier(base_hash, false)?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::Amendment);
        identifier.base = Some(Box::new(base));
        identifier.number = number;
        identifier.year = year;
        Ok(identifier)
    }

    fn build_flat_interpretation(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let year = node_str(parsed, "trailing_year");
        let mut base_hash = parsed.clone();
        base_hash.remove("interpretation");
        base_hash.remove("trailing_month");
        base_hash.remove("trailing_year");
        let base = self.build_single_identifier(base_hash, false)?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::InterpretationIdentifier);
        identifier.base = Some(Box::new(base));
        identifier.year = year;
        Ok(identifier)
    }

    fn build_interpretation_supplement(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let base = parse_single(&self.reconstruct_base_string(&as_hash(&parsed["base"])))?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::InterpretationIdentifier);
        identifier.base = Some(Box::new(base));
        identifier.year = node_str(parsed, "int_year");
        Ok(identifier)
    }

    fn build_amendment_supplement(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let base = parse_single(&self.reconstruct_base_string(&as_hash(&parsed["base"])))?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::Amendment);
        identifier.base = Some(Box::new(base));
        identifier.number = node_str(parsed, "amd_number");
        identifier.year = node_str(parsed, "amd_year");
        Ok(identifier)
    }

    fn build_conformance_supplement(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let base = parse_single(&self.reconstruct_base_string(&as_hash(&parsed["base"])))?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::ConformanceIdentifier);
        identifier.base = Some(Box::new(base));
        identifier.number = node_str(parsed, "conf_number");
        identifier.year = node_str(parsed, "conf_year");
        Ok(identifier)
    }

    /// The multi-publisher joint construction (the ISO-led and IEEE-led
    /// faces, the D= designators, the printed-joint standard and the joint
    /// project draft).
    fn build_joint_development(&self, mut parsed: Tree) -> IeeeResult<IeeeIdentifier> {
        let mut attributes = Attrs::default();

        // The trademark mark (™ / ®) after the number.
        if node_has(&parsed, "trademark") {
            attributes.trademark = true;
        }

        if node_has(&parsed, "joint_publishers") {
            let joint_pub_str = node_str(&parsed, "joint_publishers").unwrap_or_default();
            let pubs: Vec<String> = joint_pub_str.split('/').map(str::to_string).collect();
            attributes.publisher = pubs.first().cloned();
            attributes.copublisher = Some(pubs.iter().skip(1).cloned().collect());
            attributes.publishers = Some(pubs);
        } else if node_has(&parsed, "publishers") {
            let pub_data = as_hash(&parsed["publishers"]);
            let lead = node_str(&pub_data, "publisher").unwrap_or_default();
            let copubs: Vec<String> = if node_has(&pub_data, "copublishers") {
                node_list(&pub_data, "copublishers")
                    .iter()
                    .filter_map(|cp| node_str(&as_hash(cp), "copublisher"))
                    .collect()
            } else {
                Vec::new()
            };
            let mut all = vec![lead.clone()];
            all.extend(copubs.iter().cloned());
            attributes.publishers = Some(all);
            attributes.publisher = Some(lead);
            attributes.copublisher = Some(copubs);
        }

        let mut code_parts: Vec<String> = Vec::new();
        if let Some(part) = node_str(&parsed, "part") {
            code_parts.push(part);
        }
        for subpart in node_list(&parsed, "subpart") {
            if let Some(value) = extract_value(&subpart) {
                code_parts.push(value);
            }
        }
        let mut code_str = node_str(&parsed, "number");
        if code_str.is_some() && !code_parts.is_empty() {
            let sep = if node_has(&parsed, "iec_label_dash") {
                "-"
            } else {
                "."
            };
            static LEADING_SEP: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^[._-]"));
            code_str = Some(format!(
                "{}{}",
                code_str.unwrap_or_default(),
                code_parts
                    .iter()
                    .map(|part| {
                        if LEADING_SEP.is_match(part) {
                            part.clone()
                        } else {
                            format!("{sep}{part}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("")
            ));
        }
        // P = project (a draft): identity-bearing, preserved as spelled.
        if node_has(&parsed, "project_marker") {
            if let Some(code) = &code_str {
                code_str = Some(format!("P{code}"));
            }
        }
        if let Some(code) = &code_str {
            if let Some(code_obj) = IeeeCode::parse(code) {
                attributes.code_obj = Some(code_obj.clone());
                attributes.number = Some(code_obj.number.clone());
                if let Some(prefix) = &code_obj.prefix {
                    attributes.prefix = Some(prefix.clone());
                }
                if !code_obj.parts.is_empty() {
                    attributes.parts = code_obj.parts.clone();
                }
                if let Some(separator) = &code_obj.original_separator {
                    attributes.separator = Some(separator.clone());
                }
            }
        }

        if node_has(&parsed, "year") {
            attributes.year = node_str(&parsed, "year");
        } else if node_has(&parsed, "edition_year") {
            attributes.year = node_str(&parsed, "edition_year");
        }
        if node_has(&parsed, "month") {
            attributes.month = node_str(&parsed, "month");
        }
        if node_has(&parsed, "draft_year") {
            if attributes.year.is_none() {
                attributes.year = node_str(&parsed, "draft_year");
            }
            if attributes.month.is_none() {
                attributes.month = node_str(&parsed, "draft_month");
            }
        }
        if let Some(status) = node_str(&parsed, "draft_status") {
            attributes.draft_status = Some(status);
        }
        // A dash_year tail is the identity year when the slots are otherwise
        // empty.
        if attributes.year.is_none() && node_has(&parsed, "dash_year") {
            static LEADING_PUNCT: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^[-:]"));
            static FOUR_DIGITS: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{4}$"));
            let dash_year = LEADING_PUNCT
                .replace(&node_str(&parsed, "dash_year").unwrap_or_default(), "")
                .into_owned();
            if FOUR_DIGITS.is_match(&dash_year) {
                attributes.year = Some(dash_year);
            }
        }
        // The IEEE-led tail word-stage composes the D= designator with the
        // glued 6-digit date.
        if node_has(&parsed, "tail_iso_stage")
            && node_has(&parsed, "printed_month_year")
            && node_has(&parsed, "part")
        {
            let stage = node_str(&parsed, "tail_iso_stage");
            let year = node_str(&parsed, "year").unwrap_or_default();
            let month_name = node_str(&parsed, "month")
                .map(|month| month.trim_end_matches('.').to_string())
                .unwrap_or_default();
            let month_num = draft_month_number(&month_name);
            if let (Some(stage), Some(month_num)) = (stage, month_num) {
                attributes.ieee_draft = Some(format!("D={stage}-{year}{month_num:0>2}"));
                parsed.remove("year");
                parsed.remove("month");
                parsed.remove("printed_month_year");
                attributes.year = None;
                attributes.month = None;
                // The ISO-led lists converge to the published-Std identity.
                if attributes.publisher.as_deref() != Some("IEEE") {
                    parsed.insert(
                        "iso_published".to_string(),
                        Value::Object(
                            [("value".to_string(), Value::String(String::new()))]
                                .into_iter()
                                .collect(),
                        ),
                    );
                    if let Some(record) = locate_stage("Std") {
                        attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
                    }
                }
            }
        }

        // The `/E-<n>` suffix captures the bare ordinal (`edition_e`): the
        // normalised edition is `<n>.0`, as the Ruby builder reads it.
        if node_has(&parsed, "edition") {
            attributes.edition = node_str(&parsed, "edition");
        } else if let Some(edition_e) = node_str(&parsed, "edition_e") {
            attributes.edition = Some(format!("{edition_e}.0"));
        }
        if node_has(&parsed, "edition_month") {
            attributes.edition_month = node_str(&parsed, "edition_month");
        }

        if node_has(&parsed, "draft_version") {
            let draft_ver = node_str(&parsed, "draft_version")
                .unwrap_or_default()
                .trim_start_matches('D')
                .to_string();
            static STAGE_DATE: LazyLock<Regex> = LazyLock::new(|| {
                crate::regex_cache::cached_regex(
                    r"^(FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)(\d+)?(?:-([A-Za-z]+)(\d{4}))?$",
                )
            });
            static FOUR_DIGIT_YEAR: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^(19|20)\d\d$"));
            static NUMERIC_MONTH: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{1,2}$"));
            if let Some(caps) = STAGE_DATE.captures(&draft_ver) {
                let month_num = caps.get(3).and_then(|m| draft_month_number(m.as_str()));
                let stage_word = format!(
                    "{}{}",
                    caps.get(1).map(|m| m.as_str()).unwrap_or_default(),
                    caps.get(2).map(|m| m.as_str()).unwrap_or_default()
                );
                attributes.ieee_draft = Some(match (caps.get(3), month_num) {
                    (Some(_), Some(month_num)) => format!(
                        "D={stage_word}-{}{month_num:0>2}",
                        caps.get(4).map(|m| m.as_str()).unwrap_or_default()
                    ),
                    _ => format!("D={stage_word}"),
                });
                attributes.draft = None;
                attributes.year = None;
                attributes.month = None;
            } else if !draft_ver.is_empty() {
                if node_has(&parsed, "draft_month") && parsed.get("iso_stage").is_none() {
                    let dm = node_str(&parsed, "draft_month").unwrap_or_default();
                    let dy = node_str(&parsed, "draft_year").unwrap_or_default();
                    let month_num = draft_month_number(dm.trim_end_matches('.'));
                    let is_ieee_csa = attributes.publishers.as_deref()
                        == Some(&["IEEE".to_string(), "CSA".to_string()][..]);
                    if is_ieee_csa && month_num.is_some() && !dy.is_empty() {
                        let padded_month = format!("{:0>2}", month_num.unwrap_or_default());
                        let glued = IeeeDraft::from_spec(DraftSpec {
                            version: format!("{draft_ver}-{dy}-{padded_month}"),
                            ..DraftSpec::default()
                        });
                        attributes.draft = Some(glued.render());
                    } else {
                        let draft = IeeeDraft::from_spec(DraftSpec {
                            version: draft_ver.clone(),
                            month: (!dm.is_empty()).then_some(dm),
                            year: (!dy.is_empty()).then_some(dy),
                            comma_before_month: Some(true),
                            ..DraftSpec::default()
                        });
                        attributes.draft = Some(draft.render());
                    }
                    if parsed.get("year").is_none() {
                        attributes.year = None;
                    }
                    if parsed.get("month").is_none() {
                        attributes.month = None;
                    }
                } else if node_has(&parsed, "draft_year") && parsed.get("iso_stage").is_none() {
                    static LEADING_COMMA: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"^[, ]+"));
                    let draft_year = LEADING_COMMA
                        .replace(&node_str(&parsed, "draft_year").unwrap_or_default(), "")
                        .into_owned();
                    let draft = IeeeDraft::from_spec(DraftSpec {
                        version: draft_ver.clone(),
                        year: (!draft_year.is_empty()).then_some(draft_year),
                        ..DraftSpec::default()
                    });
                    attributes.draft = Some(draft.render());
                    if parsed.get("year").is_none() {
                        attributes.year = None;
                    }
                } else if attributes.publishers.as_deref()
                    == Some(&["IEEE".to_string(), "CSA".to_string()][..])
                    && parsed.get("iso_stage").is_none()
                    && FOUR_DIGIT_YEAR.is_match(&node_str(&parsed, "year").unwrap_or_default())
                    && NUMERIC_MONTH.is_match(&node_str(&parsed, "month").unwrap_or_default())
                {
                    let glued = IeeeDraft::from_spec(DraftSpec {
                        version: format!(
                            "{draft_ver}-{}-{}",
                            node_str(&parsed, "year").unwrap_or_default(),
                            node_str(&parsed, "month").unwrap_or_default()
                        ),
                        ..DraftSpec::default()
                    });
                    attributes.draft = Some(glued.render());
                    attributes.year = None;
                    attributes.month = None;
                } else {
                    attributes.ieee_draft = Some(format!("D{draft_ver}"));
                }
            }
        }

        // The "(E)" edition marker of an ISO/IEC label rides on the joint
        // reference as parenthetical content.
        if node_has(&parsed, "parameters") {
            let parenthetical = as_hash(&parsed["parameters"]);
            if let Some(content) = node_str(&parenthetical, "parenthetical_content") {
                attributes.parenthetical_content = Some(content);
            }
        }
        if attributes.parenthetical_content.is_none() && node_has(&parsed, "edition_marker") {
            attributes.parenthetical_content = node_str(&parsed, "edition_marker");
        }
        if node_has(&parsed, "redline") {
            attributes.redline = true;
        }
        // The joint stage-draft clause.
        if node_has(&parsed, "draft_iso_stage") {
            let raw_stage = format!(
                "{}{}",
                node_str(&parsed, "draft_stage_d").unwrap_or_default(),
                node_str(&parsed, "draft_iso_stage").unwrap_or_default()
            );
            let stage_text = match raw_stage.strip_prefix('D') {
                Some(rest) if ["PWI", "NP", "WD", "CD", "CDV", "DIS", "FDIS"].contains(&rest) => {
                    rest.to_string()
                }
                _ => raw_stage,
            };
            let joint_version = node_str(&parsed, "draft_version").or_else(|| {
                parsed
                    .get("draft")
                    .map(as_hash)
                    .and_then(|draft| node_str(&draft, "draft_version"))
            });
            let mut joint_draft = match &joint_version {
                Some(version) => format!("D{}={stage_text}", version.trim_start_matches('D')),
                None => format!("D={stage_text}"),
            };
            if let Some(iteration) = node_str(&parsed, "draft_iso_iteration") {
                joint_draft.push_str(&format!(".{iteration}"));
            }
            if let Some(stage_year) = node_str(&parsed, "draft_stage_year") {
                joint_draft.push_str(&stage_year);
            }
            attributes.ieee_draft = Some(joint_draft);
        }

        // P + a /D designator is a DRAFT, never a printed Std.
        static LEADING_DIGIT: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d"));
        let numeric_draft = node_has(&parsed, "draft_version")
            && LEADING_DIGIT.is_match(&node_str(&parsed, "draft_version").unwrap_or_default());
        let p_with_draft = (node_has(&parsed, "project_marker") || numeric_draft)
            && (node_has(&parsed, "draft_version")
                || node_has(&parsed, "draft_iso_stage")
                || node_has(&parsed, "draft_month")
                || node_has(&parsed, "draft_year"));
        if p_with_draft && parsed.get("project_marker").is_none() {
            attributes.project_marker = true;
            parsed.insert("project_marker".to_string(), Value::String("P".to_string()));
        }
        let parenthetical_only = parsed.get("year").is_none()
            && node_has(&parsed, "parameters")
            && node_has(&as_hash(&parsed["parameters"]), "parenthetical_content");
        if node_has(&parsed, "iso_published")
            && parsed.get("iso_stage").is_none()
            && !p_with_draft
            && (node_has(&parsed, "printed_dash_year")
                || node_has(&parsed, "printed_month_year")
                || (numeric_draft && node_has(&parsed, "draft_month"))
                || parenthetical_only)
        {
            // The catalogue-PRINTED joint form: a Standard carrying
            // publisher/copublisher renders as printed.
            let sep = if node_has(&parsed, "part_dash") {
                "-"
            } else {
                "."
            };
            static LEADING_SEP: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex(r"^[._-]"));
            let part_value = node_str(&parsed, "part");
            let mut printed_code = node_str(&parsed, "number").unwrap_or_default();
            if let Some(part) = &part_value {
                printed_code.push_str(&if LEADING_SEP.is_match(part) {
                    part.clone()
                } else {
                    format!("{sep}{part}")
                });
            }
            if let Some(subpart) = node_str(&parsed, "subpart") {
                if !subpart.is_empty() {
                    printed_code.push_str(&subpart);
                }
            }
            if node_has(&parsed, "project_marker") {
                printed_code = format!("P{printed_code}");
            }
            let mut printed_attrs = Attrs {
                publisher: attributes.publisher.clone(),
                copublisher: attributes.copublisher.clone(),
                ..Attrs::default()
            };
            if let Some(record) = locate_stage("Std") {
                printed_attrs.typed_stage = Some(IeeeTypedStage::from_record(record));
            }
            if node_has(&parsed, "trademark") {
                printed_attrs.trademark = true;
            }
            let mut final_code = printed_code.clone();
            if node_has(&parsed, "printed_dash_year") && node_has(&parsed, "month") {
                final_code = format!(
                    "{printed_code}-{}-{}",
                    attributes.year.clone().unwrap_or_default(),
                    attributes.month.clone().unwrap_or_default()
                );
            } else if node_has(&parsed, "printed_dash_year") {
                printed_attrs.year = attributes.year.clone();
            } else if node_has(&parsed, "printed_month_year") {
                printed_attrs.year = attributes.year.clone();
                printed_attrs.month = attributes.month.clone();
            } else if node_has(&parsed, "draft_month") {
                printed_attrs.year = node_str(&parsed, "draft_year");
                printed_attrs.month = node_str(&parsed, "draft_month");
            }
            if let Some(code_obj) = IeeeCode::parse(&final_code) {
                printed_attrs.code_obj = Some(code_obj.clone());
                printed_attrs.number = Some(code_obj.number.clone());
                if let Some(prefix) = &code_obj.prefix {
                    printed_attrs.prefix = Some(prefix.clone());
                }
                if !code_obj.parts.is_empty() {
                    printed_attrs.parts = code_obj.parts.clone();
                }
                if let Some(separator) = &code_obj.original_separator {
                    printed_attrs.separator = Some(separator.clone());
                }
            }
            if let Some(draft) = &attributes.ieee_draft {
                printed_attrs.draft = Some(draft.clone());
            }
            printed_attrs.edition = attributes.edition.clone();
            printed_attrs.edition_month = attributes.edition_month.clone();
            if node_has(&parsed, "parameters") {
                let parenthetical = as_hash(&parsed["parameters"]);
                if let Some(content) = node_str(&parenthetical, "parenthetical_content") {
                    printed_attrs.parenthetical_content = Some(content);
                }
            }
            return Ok(printed_attrs.into_identifier(IeeeKind::Standard));
        }

        if attributes.publisher.is_none() {
            attributes.publisher = Some("IEEE".to_string());
        }
        if attributes.copublisher.is_none() {
            attributes.copublisher = Some(Vec::new());
        }
        if attributes.publishers.is_none() {
            let mut publishers = vec![attributes.publisher.clone().unwrap_or_default()];
            publishers.extend(attributes.copublisher.clone().unwrap_or_default());
            attributes.publishers = Some(publishers);
        }
        let d_eq_input = self.original_input.contains("/D=");
        let stage_word_for_gate = node_str(&parsed, "iso_stage").unwrap_or_default();
        static ENDING_DIGIT: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"\d$"));
        if node_has(&parsed, "iso_stage")
            && (node_has(&parsed, "draft_stage_year")
                || (d_eq_input && ENDING_DIGIT.is_match(&stage_word_for_gate)))
        {
            let stage_word = stage_word_for_gate.clone();
            if attributes.publishers.as_ref().is_none_or(Vec::is_empty) {
                attributes.publishers = Some(vec!["IEEE".to_string()]);
                attributes.publisher = Some("IEEE".to_string());
                attributes.copublisher = Some(Vec::new());
            }
            attributes.ieee_draft = Some(format!(
                "D={stage_word}{}",
                node_str(&parsed, "draft_stage_year").unwrap_or_default()
            ));
            if let Some(record) = locate_stage(&stage_word) {
                attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
            }
            attributes.lead_party = Some("IEEE".to_string());
            attributes.year = None;
            attributes.month = None;
        }
        if node_has(&parsed, "iso_stage") {
            let bare_ieee_project = node_has(&parsed, "project_marker")
                && attributes.publisher.as_deref() == Some("IEEE")
                && attributes.copublisher.as_ref().is_none_or(Vec::is_empty);
            if !bare_ieee_project {
                attributes.lead_party = Some("ISO".to_string());
            }
            let mut stage_abbr = node_str(&parsed, "iso_stage");
            if bare_ieee_project && parsed.get("draft_stage_year").is_none() {
                let mut date = String::new();
                if let Some(year) = &attributes.year {
                    date = format!("-{year}");
                    let month = attributes.month.clone().unwrap_or_default();
                    if !month.is_empty() {
                        static NUMERIC: LazyLock<Regex> =
                            LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d+$"));
                        let month_num = if NUMERIC.is_match(&month) {
                            month.parse::<i64>().ok().map(|value| value.to_string())
                        } else {
                            draft_month_number(month.trim_end_matches('.'))
                                .and_then(|number| number.parse::<i64>().ok())
                                .map(|value| value.to_string())
                        };
                        if let Some(month_num) = month_num {
                            date.push_str(&format!("{month_num:0>2}"));
                        }
                    }
                }
                attributes.ieee_draft = Some(format!(
                    "D={}{date}",
                    stage_abbr.clone().unwrap_or_default()
                ));
                if let Some(abbr) = &stage_abbr {
                    if let Some(record) = locate_stage(abbr) {
                        attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
                    }
                }
                attributes.lead_party = Some("IEEE".to_string());
                attributes.year = None;
                attributes.month = None;
            }
            let stage_iteration = node_str(&parsed, "iso_stage_iteration");
            if let (Some(abbr), Some(iteration)) = (&mut stage_abbr, stage_iteration) {
                abbr.push_str(&iteration);
            }
            if !bare_ieee_project {
                attributes.iso_stage = stage_abbr.clone();
            }
            if let Some(abbr) = &stage_abbr {
                if !bare_ieee_project {
                    if let Some(record) = locate_stage(abbr) {
                        attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
                    }
                }
            }
        } else if node_has(&parsed, "iso_published") {
            attributes.lead_party = Some("ISO".to_string());
        } else {
            attributes.lead_party = Some("IEEE".to_string());
            attributes.type_word = Some("P".to_string());
            if (node_has(&parsed, "draft_iso_stage") || node_has(&parsed, "tail_iso_stage"))
                && attributes.publisher.as_deref() == Some("ISO")
            {
                if let Some(record) = locate_stage("Std") {
                    attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
                }
            } else if let Some(record) = locate_stage("P") {
                attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
            }
        }

        // A plain IEEE-designator draft on joint publishers builds as the
        // project draft its bare-IEEE twin already pins.
        if attributes.draft.is_some()
            && parsed.get("iso_stage").is_none()
            && parsed.get("iec_stage").is_none()
            && parsed.get("amd_number").is_none()
        {
            let publishers = attributes.publishers.clone().unwrap_or_default();
            // A "P" prefix is the project marker itself: it must not ride
            // the code columns.
            let mut project_attrs = Attrs {
                draft: attributes.draft.clone(),
                number: attributes.number.clone(),
                prefix: attributes.prefix.clone().filter(|prefix| prefix != "P"),
                parts: if attributes.parts.is_empty() {
                    Vec::new()
                } else {
                    attributes.parts.clone()
                },
                separator: attributes.separator.clone(),
                project_marker: true,
                ..Attrs::default()
            };
            if !publishers.is_empty() {
                project_attrs.publisher = Some(publishers[0].clone());
                if publishers.len() > 1 {
                    project_attrs.copublisher = Some(publishers[1..].to_vec());
                }
            }
            project_attrs.draft_status = attributes.draft_status.clone();
            if node_has(&parsed, "trademark") {
                project_attrs.trademark = true;
            }
            let stripped = IeeeCode::from_columns(
                project_attrs.prefix.clone(),
                project_attrs.number.clone().unwrap_or_default(),
                project_attrs.parts.clone(),
                project_attrs.separator.clone(),
            )
            .render();
            if let Some(stripped_obj) = IeeeCode::parse(&stripped) {
                project_attrs.code_obj = Some(stripped_obj);
            }
            return Ok(project_attrs.into_identifier(IeeeKind::ProjectDraftIdentifier));
        }

        // The iso_published joint rows normalize the publisher order to
        // ISO-first; the project rows keep the printed order.
        let draft_bearing = node_has(&parsed, "project_marker")
            || node_has(&parsed, "draft_version")
            || node_has(&parsed, "draft")
            || node_has(&parsed, "draft_iso_stage")
            || node_has(&parsed, "draft_stage_year");
        if node_has(&parsed, "iso_published")
            && parsed.get("iso_stage").is_none()
            && !draft_bearing
            && attributes.publishers.is_some()
        {
            let mut publishers = attributes.publishers.clone().unwrap_or_default();
            publishers.sort_by_key(|publisher| publisher == "IEEE");
            attributes.publisher = publishers.first().cloned();
            attributes.copublisher = Some(publishers.iter().skip(1).cloned().collect());
            attributes.publishers = Some(publishers);
        }

        let joint = attributes.into_identifier(IeeeKind::JointDevelopment);
        if parsed.get("amd_number").is_none() {
            return Ok(joint);
        }
        let mut amendment = IeeeIdentifier::new(IeeeKind::Amendment);
        amendment.base = Some(Box::new(joint));
        amendment.number = node_str(&parsed, "amd_number");
        amendment.year = node_str(&parsed, "amd_year");
        Ok(amendment)
    }

    /// The IEEE/ASTM SI/PSI construction.
    fn build_si_psi(&self, mut parsed: Tree) -> IeeeResult<IeeeIdentifier> {
        let mut attributes = Attrs::default();
        let si_type = node_str(&parsed, "si_type");

        if parsed.get("draft_version").is_none() && parsed.get("draft_version_scalar").is_some() {
            let scalar = parsed
                .remove("draft_version_scalar")
                .expect("checked above");
            parsed.insert("draft_version".to_string(), scalar);
        }
        let pub_src = parsed
            .get("publishers")
            .or_else(|| parsed.get("publishers_scalar"))
            .cloned();
        if let Some(pub_src) = pub_src {
            let publishers_str = extract_value(&pub_src).unwrap_or_default();
            let pubs: Vec<&str> = publishers_str.split('/').collect();
            attributes.publisher = pubs.first().map(|publisher| (*publisher).to_string());
            if pubs.len() > 1 {
                attributes.copublisher = Some(pubs[1..].iter().map(|p| (*p).to_string()).collect());
            }
        }
        if let Some(code_str) = node_str(&parsed, "number") {
            if let Some(code_obj) = IeeeCode::parse(&code_str) {
                attributes.code_obj = Some(code_obj.clone());
                attributes.number = Some(code_obj.number.clone());
                if let Some(prefix) = &code_obj.prefix {
                    attributes.prefix = Some(prefix.clone());
                }
                if !code_obj.parts.is_empty() {
                    attributes.parts = code_obj.parts.clone();
                }
                if let Some(separator) = &code_obj.original_separator {
                    attributes.separator = Some(separator.clone());
                }
            }
        }
        if let Some(si_type) = &si_type {
            attributes.typed_stage = si_stage(si_type);
        }
        if node_has(&parsed, "trademark") {
            attributes.trademark = true;
        }
        if si_type.as_deref() == Some("PSI") && node_has(&parsed, "draft_version") {
            attributes.draft = Some(
                IeeeDraft::from_spec(DraftSpec {
                    version: node_str(&parsed, "draft_version").unwrap_or_default(),
                    ..DraftSpec::default()
                })
                .render(),
            );
        }
        if node_has(&parsed, "year") {
            attributes.year = node_str(&parsed, "year");
        }
        if node_has(&parsed, "month") {
            attributes.month = node_str(&parsed, "month");
        }
        if node_has(&parsed, "relationship_type") || node_has(&parsed, "relationship_clause") {
            attributes.relationships = self.build_relationships(&parsed);
        }
        handle_parameters(&parsed, &mut attributes);
        Ok(attributes.into_identifier(IeeeKind::SiStandard))
    }

    /// The multi-numbered construction.
    fn build_multi_numbered(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let primary =
            self.build_single_identifier(as_hash(&parsed["primary_identifier"]), false)?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::MultiNumberedIdentifier);
        identifier.primary_identifier = Some(Box::new(primary));
        if node_has(parsed, "secondary_crossref") {
            let crossref = node_str(parsed, "secondary_crossref").unwrap_or_default();
            let mut secondary = IeeeIdentifier::new(IeeeKind::Standard);
            secondary.publisher = "IEEE".to_string();
            secondary.number = Some(crossref.strip_prefix('/').unwrap_or(&crossref).to_string());
            identifier.secondary_identifier = Some(Box::new(secondary));
        } else if node_has(parsed, "secondary_joint") {
            let secondary =
                self.build_single_identifier(as_hash(&parsed["secondary_joint"]), true)?;
            identifier.secondary_identifier = Some(Box::new(secondary));
        }
        Ok(identifier)
    }

    /// The IEEE/CSA dual publication.
    fn build_csa_dual_published(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let ieee = self.build_single_identifier(as_hash(&parsed["ieee_portion"]), false)?;
        // The CSA portion normalizes "No." to the catalogue's "NO.".
        static NO_DOT: LazyLock<Regex> =
            LazyLock::new(|| crate::regex_cache::cached_regex(r"\bNo\."));
        let csa_string = NO_DOT
            .replace_all(&node_str(parsed, "csa_portion").unwrap_or_default(), "NO.")
            .into_owned();
        let mut identifier = IeeeIdentifier::new(IeeeKind::CsaDualPublished);
        identifier.year = ieee.year.clone();
        identifier.typed_stage = ieee.typed_stage.clone();
        identifier.csa_string = Some(csa_string);
        identifier.ieee_identifier = Some(Box::new(ieee));
        Ok(identifier)
    }

    /// The `S`-designated IPSPE cross-reference form.
    fn build_s_designation(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let mut attributes = Attrs {
            number: node_str(parsed, "s_number"),
            publisher: Some(node_str(parsed, "publisher").unwrap_or_else(|| "IEEE".to_string())),
            type_word: Some("Std".to_string()),
            ..Attrs::default()
        };
        if let Some(record) = locate_stage("Std") {
            attributes.typed_stage = Some(IeeeTypedStage::from_record(record));
        }
        if node_has(parsed, "ipcea_copub") {
            attributes.crossref = node_str(parsed, "ipcea_copub");
        }
        if node_has(parsed, "trademark") {
            attributes.trademark = true;
        }
        handle_parameters(parsed, &mut attributes);
        Ok(attributes.into_identifier(IeeeKind::Standard))
    }

    /// The two-AIEE dual publication.
    fn build_combined_aiee(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let first = self.build_aiee(&as_hash(&parsed["first_aiee"]))?;
        let second = self.build_aiee(&as_hash(&parsed["second_aiee"]))?;
        let mut identifier = IeeeIdentifier::new(IeeeKind::DualPublished);
        identifier.first_identifier = Some(Box::new(first));
        identifier.second_identifier = Some(Box::new(second));
        Ok(identifier)
    }

    /// The IEC/IEEE copublished wrapper.
    fn build_iec_ieee_copublished(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let mut content_raw = node_str(parsed, "content");
        // The copublished rule slurps the whole tail into `content`; a
        // trademark mark inside it ("IEC/IEEE 60079-30-1™:2025") is
        // round-tripped as the identifier's `trademark` flag, not kept in
        // the tokenised number columns.
        let trademark = content_raw
            .as_deref()
            .is_some_and(|content| content.contains('™') || content.contains('®'));
        if let (true, Some(content)) = (trademark, content_raw.as_mut()) {
            *content = content.replace(['™', '®'], "");
        }
        let mut copublished_number: Option<String> = None;
        let mut draft_info: Option<String> = None;
        let mut iec_year: Option<String> = None;
        let mut date_info: Option<String> = None;
        let mut relationships: Vec<IeeeRelationship> = Vec::new();

        if let Some(content_raw) = content_raw {
            // A bare revision narrative is the same relationship prose as the
            // parenthetical form.
            let mut content = content_raw;
            static BARE_REVISION: LazyLock<Regex> = LazyLock::new(|| {
                crate::regex_cache::cached_regex(r"^(.+?) (Revis(?:ion|on) (?:of|to) IEEE Std .+)$")
            });
            if let Some(caps) = BARE_REVISION.captures(&content) {
                content = format!(
                    "{} ({})",
                    caps.get(1).map(|m| m.as_str()).unwrap_or_default(),
                    caps.get(2).map(|m| m.as_str()).unwrap_or_default()
                );
            }
            copublished_number = Some(if let Some(index) = content.find(" IEC:") {
                content[..index].trim().to_string()
            } else if content.contains(", ") {
                content.split(", ").next().unwrap_or("").trim().to_string()
            } else if content.contains(" (") {
                content.split(" (").next().unwrap_or("").trim().to_string()
            } else {
                content.trim().to_string()
            });
            if let Some(number) = copublished_number.clone() {
                if number.contains("/D") {
                    let mut parts = number.splitn(2, "/D");
                    copublished_number = parts.next().map(str::to_string);
                    draft_info = parts.next().map(|rest| format!("/D{rest}"));
                }
            }
            if let Some(index) = content.find("IEC:") {
                let iec_part = &content[index + "IEC:".len()..];
                iec_year = iec_part.split(' ').next().map(str::to_string);
            }
            // The parenthetical tail is classified, not swallowed.
            if content.contains(" (") {
                let date_part = &content[content.find(" (").expect("checked") + 2..];
                if date_part.contains(')') {
                    let tail = date_part.split(')').next().unwrap_or("");
                    static REVISION_OF: LazyLock<Regex> = LazyLock::new(|| {
                        crate::regex_cache::cached_regex(
                            r"^Revis(?:ion|on) (?:of|to) IEEE Std (.+)$",
                        )
                    });
                    static PRINT_DATE: LazyLock<Regex> =
                        LazyLock::new(|| crate::regex_cache::cached_regex(r"^\d{2}/\d{2}$"));
                    if let Some(caps) = REVISION_OF.captures(tail) {
                        let related = caps
                            .get(1)
                            .map(|m| m.as_str().to_string())
                            .unwrap_or_default();
                        let parsed_related = parse_single(&related).unwrap_or_else(|_| {
                            let mut fallback = IeeeIdentifier::new(IeeeKind::Standard);
                            fallback.parenthetical_content = Some(related.clone());
                            fallback
                        });
                        relationships.push(IeeeRelationship {
                            relationship_type: "revision_of".to_string(),
                            related_ids: vec![parsed_related],
                            intermediate_amendments: Vec::new(),
                            approved_amendments: false,
                        });
                    } else if PRINT_DATE.is_match(tail) {
                        // A print date is non-identity: dropped.
                    } else {
                        date_info = Some(tail.to_string());
                    }
                }
            }
        }

        let mut identifier = IeeeIdentifier::new(IeeeKind::IecIeeeCopublished);
        identifier.trademark = trademark;
        identifier.draft_info = draft_info;
        identifier.iec_year = iec_year;
        identifier.date_info = date_info;
        identifier.relationships = relationships;
        copublished_structured(&mut identifier, copublished_number.as_deref());
        Ok(identifier)
    }

    // --- AIEE / IRE / NESC builders ------------------------------------------

    /// The AIEE construction.
    pub(super) fn build_aiee(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let type_str = node_str(parsed, "type");
        let mut attributes = Attrs {
            publisher: Some("AIEE".to_string()),
            type_word: match &type_str {
                Some(type_text) if type_text.starts_with("Standard") => Some("No".to_string()),
                _ => type_str.clone(),
            },
            ..Attrs::default()
        };

        let number_value = parsed.get("number").cloned();
        let code_str: Option<String> = match &number_value {
            Some(Value::Object(_)) | Some(Value::Array(_)) => {
                let number_map = as_hash(number_value.as_ref().expect("checked"));
                let main = node_str(&number_map, "main_number");
                let paren = number_map.get("parenthetical").map(as_hash);
                let alt = paren
                    .as_ref()
                    .and_then(|paren| node_str(paren, "alt_number"));
                match (alt, main) {
                    (Some(alt), Some(main)) => Some(format!("{main} ({alt})")),
                    (None, main) => main,
                    _ => None,
                }
            }
            _ => number_value.as_ref().and_then(extract_value),
        };
        if let Some(code_str) = &code_str {
            if let Some(code_obj) = IeeeCode::parse(code_str) {
                attributes.code_obj = Some(code_obj.clone());
                attributes.number = Some(code_obj.number.clone());
                if let Some(prefix) = &code_obj.prefix {
                    attributes.prefix = Some(prefix.clone());
                }
                if !code_obj.parts.is_empty() {
                    attributes.parts = code_obj.parts.clone();
                }
                if let Some(separator) = &code_obj.original_separator {
                    attributes.separator = Some(separator.clone());
                }
            }
        }
        attributes.year = node_str(parsed, "year");
        let month_str = node_str(parsed, "month");
        if month_str.is_some() {
            attributes.month = month_str.clone();
        }
        let separator_str = node_str(parsed, "separator");
        if separator_str.is_some() {
            attributes.date_separator = separator_str.clone();
        }
        attributes.original_format = Some(
            if separator_str.is_some() || month_str.is_some() {
                "long"
            } else {
                "short"
            }
            .to_string(),
        );
        if node_has(parsed, "trademark") {
            attributes.trademark = true;
        }
        Ok(attributes.into_identifier(IeeeKind::Aiee))
    }

    /// The IRE construction.
    pub(super) fn build_ire(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let mut attributes = Attrs {
            publisher: node_str(parsed, "publisher"),
            type_word: node_str(parsed, "type"),
            ..Attrs::default()
        };
        if let Some(number_str) = node_str(parsed, "number") {
            if let Some(code_obj) = IeeeCode::parse(&number_str) {
                attributes.number = Some(code_obj.number.clone());
                if let Some(prefix) = &code_obj.prefix {
                    attributes.prefix = Some(prefix.clone());
                }
                if !code_obj.parts.is_empty() {
                    attributes.parts = code_obj.parts.clone();
                }
                if let Some(separator) = &code_obj.original_separator {
                    attributes.separator = Some(separator.clone());
                }
            }
        }
        if let Some(year_str) = node_str(parsed, "year") {
            let year_int: i64 = year_str.parse().unwrap_or_default();
            attributes.year = Some(if (12..=63).contains(&year_int) {
                (year_int + 1900).to_string()
            } else {
                year_int.to_string()
            });
        }
        if let Some(full_year) = node_str(parsed, "full_year") {
            attributes.year = Some(
                full_year
                    .parse::<i64>()
                    .map(|value| value.to_string())
                    .unwrap_or(full_year),
            );
        }
        if node_has(parsed, "trademark") {
            attributes.trademark = true;
        }
        Ok(attributes.into_identifier(IeeeKind::Ire))
    }

    /// The NESC construction (the builder's class dispatch).
    fn build_nesc(&self, parsed: &Tree) -> IeeeResult<IeeeIdentifier> {
        let mut kind = IeeeKind::NescEdition;
        if node_has(parsed, "preprint") {
            kind = IeeeKind::NescPreprint;
        } else if node_has(parsed, "draft") {
            kind = IeeeKind::NescDraft;
        } else if let Some(Value::String(variant)) = parsed.get("variant") {
            if variant == "Handbook" {
                kind = IeeeKind::NescHandbook;
            } else if variant == "Redline" {
                kind = IeeeKind::NescRedline;
            }
        }
        if kind == IeeeKind::NescEdition && node_has(parsed, "code") {
            kind = IeeeKind::NescStandard;
        }
        let mut identifier = IeeeIdentifier::new(kind);
        let code = node_str(parsed, "code").unwrap_or_else(|| "C2".to_string());
        if let Some(code_obj) = IeeeCode::parse(&code) {
            identifier.number = Some(code_obj.number.clone());
            if let Some(prefix) = &code_obj.prefix {
                identifier.prefix = Some(prefix.clone());
            }
            if !code_obj.parts.is_empty() {
                identifier.parts = code_obj.parts.clone();
            }
        }
        identifier.year = parsed.get("year").and_then(extract_value);
        identifier.variant = parsed.get("variant").and_then(extract_value);
        identifier.edition = parsed.get("edition").and_then(extract_value);
        identifier.month = parsed.get("month").and_then(extract_value);
        if node_has(parsed, "trademark") {
            identifier.trademark = true;
        }
        if node_has(parsed, "name_registered") || node_has(parsed, "abbr_registered") {
            identifier.registered = true;
        }
        if node_has(parsed, "paren_abbr") {
            identifier.abbr_suffix = true;
            if node_has(parsed, "paren_registered") {
                identifier.abbr_suffix_registered = true;
            }
        }
        Ok(identifier)
    }

    // --- relationships -------------------------------------------------------

    /// The identifier list a relationship clause names.
    fn parse_identifier_list(&self, list: &Value) -> Vec<IeeeIdentifier> {
        let entries: Vec<&Value> = match list {
            Value::Array(items) => items.iter().collect(),
            Value::Null => Vec::new(),
            other => vec![other],
        };
        entries
            .iter()
            .filter_map(|entry| entry.get("id").and_then(extract_value))
            .map(|id| match parse_single(&id) {
                Ok(identifier) => identifier,
                Err(_) => {
                    let mut fallback = IeeeIdentifier::new(IeeeKind::Standard);
                    fallback.parenthetical_content = Some(id);
                    fallback
                }
            })
            .collect()
    }

    fn relationship_from(&self, rel_data: &Tree) -> Option<IeeeRelationship> {
        let relationship_type = as_hash(rel_data.get("relationship_type")?);
        let first_key = relationship_type.keys().next()?.clone();
        let mut amendments: Vec<IeeeIdentifier> = Vec::new();
        let approved = match rel_data.get("amendments") {
            Some(value) if !matches!(value, Value::Object(_)) => {
                amendments = self.parse_identifier_list(value);
                false
            }
            Some(Value::Object(object)) => object.get("approved_amendments").is_some(),
            _ => false,
        };
        let related =
            self.parse_identifier_list(rel_data.get("related_ids").unwrap_or(&Value::Null));
        Some(IeeeRelationship {
            relationship_type: first_key,
            related_ids: related,
            intermediate_amendments: amendments,
            approved_amendments: approved,
        })
    }

    fn build_relationships(&self, parsed: &Tree) -> Vec<IeeeRelationship> {
        let mut relationships: Vec<IeeeRelationship> = Vec::new();
        if node_has(parsed, "relationship_type") || node_has(parsed, "relationship_clause") {
            if let Some(relationship) = self.relationship_from(parsed) {
                relationships.push(relationship);
            }
        }
        for rel_data in node_list(parsed, "additional_rels") {
            if let Value::Object(object) = &rel_data {
                if let Some(relationship) = self.relationship_from(&object.clone()) {
                    relationships.push(relationship);
                }
            }
        }
        relationships
    }
}

/// The joined text of a `draft_version` capture (an array of segments
/// joins; a scalar is its text).
fn joined_version(value: &Value) -> String {
    match value {
        Value::Array(items) => items
            .iter()
            .map(|item| extract_value(item).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(""),
        other => extract_value(other).unwrap_or_default(),
    }
}

/// `dropJoinedDraftSegments`: the version's sibling segments drop.
fn drop_joined_draft_segments(drafts: &mut [Tree], host: usize) {
    for (index, draft) in drafts.iter_mut().enumerate() {
        if index != host {
            draft.remove("draft_version");
        }
    }
}

/// The composite draft rule's interior key rename.
fn rename_composite(value: &mut Value) {
    if let Value::Object(object) = value {
        if object.get("draft_version").is_none() {
            if let Some(composite) = object.remove("draft_version_composite") {
                object.insert("draft_version".to_string(), composite);
            }
        }
    }
}

/// `determineIdentifierClass`.
fn determine_identifier_class(attributes: &Attrs) -> IeeeKind {
    if attributes.publisher.as_deref() == Some("AIEE") {
        return IeeeKind::Aiee;
    }
    // A stage-bearing row is a joint development whatever its type code.
    if attributes.iso_stage.is_some()
        || attributes
            .ieee_draft
            .as_deref()
            .is_some_and(|draft| draft.starts_with("D="))
    {
        return IeeeKind::JointDevelopment;
    }
    let type_code = attributes.type_word.as_deref();
    if type_code == Some("P") {
        return IeeeKind::ProjectDraftIdentifier;
    }
    if type_code == Some("SI") || type_code == Some("PSI") {
        return IeeeKind::SiStandard;
    }
    if attributes.interpretation || attributes.int_year.is_some() {
        return IeeeKind::InterpretationIdentifier;
    }
    if attributes.conf_number.is_some() {
        return IeeeKind::ConformanceIdentifier;
    }
    if attributes.cor_number.is_some() {
        return IeeeKind::Corrigendum;
    }
    if attributes.amd_number.is_some() {
        return IeeeKind::Amendment;
    }
    if attributes.adoption.is_some() {
        return IeeeKind::AdoptedStandard;
    }
    IeeeKind::Standard
}

/// `renameSupplementKeys`: the ordinal/year keys rename to `number`/`year`.
fn rename_supplement_keys(attributes: &mut Attrs) {
    let ordinal = attributes
        .cor_number
        .clone()
        .or(attributes.amd_number.clone())
        .or(attributes.conf_number.clone());
    attributes.cor_number = None;
    attributes.amd_number = None;
    attributes.conf_number = None;
    if ordinal.is_some() {
        attributes.number = ordinal;
    }
    let year = attributes
        .cor_year
        .clone()
        .or(attributes.amd_year.clone())
        .or(attributes.conf_year.clone())
        .or(attributes.int_year.clone());
    attributes.cor_year = None;
    attributes.amd_year = None;
    attributes.conf_year = None;
    attributes.int_year = None;
    if year.is_some() {
        attributes.year = year;
    }
    let month = attributes.cor_month.clone();
    attributes.cor_month = None;
    if month.is_some() {
        attributes.month = month;
    }
}

/// `handleKeyedHash`: the keyed corrigendum/amendment/conformance captures.
fn handle_keyed_hash(
    parsed: &Tree,
    key: &str,
    attributes: &mut Attrs,
    number_key: &str,
    year_key: &str,
) {
    let Some(value) = parsed.get(key) else {
        return;
    };
    if !matches!(value, Value::Object(_)) {
        return;
    }
    let data = as_hash(value);
    let number = node_str(&data, number_key);
    let year = node_str(&data, year_key);
    match number_key {
        "cor_number" => {
            attributes.cor_number = number;
            if year.is_some() {
                attributes.cor_year = year;
            }
        }
        "amd_number" => {
            attributes.amd_number = number;
            if year.is_some() {
                attributes.amd_year = year;
            }
        }
        "conf_number" => {
            attributes.conf_number = number;
            if year.is_some() {
                attributes.conf_year = year;
            }
        }
        _ => {}
    }
}

fn handle_ashrae_copub(parsed: &Tree, attributes: &mut Attrs) {
    if node_has(parsed, "ashrae_copub") {
        let data = as_hash(&parsed["ashrae_copub"]);
        attributes.ashrae_number = node_str(&data, "ashrae_number");
        if node_has(&data, "ashrae_year") {
            attributes.ashrae_year = node_str(&data, "ashrae_year");
        }
    }
}

fn handle_ieee_crossref(parsed: &Tree, attributes: &mut Attrs) {
    if node_has(parsed, "ieee_crossref") {
        let raw = node_str(parsed, "ieee_crossref").unwrap_or_default();
        attributes.crossref = Some(format!("/C{}", raw.trim_start_matches('/')));
    }
}

fn handle_reaffirmed(parsed: &Tree, attributes: &mut Attrs) {
    match parsed.get("reaffirmed") {
        Some(Value::Object(object)) => {
            let value = object.get("reaffirmed_year").or_else(|| object.get("year"));
            if let Some(value) = value {
                attributes.reaffirmed = extract_value(value);
            }
        }
        Some(_) => {
            attributes.reaffirmed = node_str(parsed, "reaffirmed");
        }
        None => {}
    }
}

fn handle_parameters(parsed: &Tree, attributes: &mut Attrs) {
    let Some(Value::Object(parameters)) = parsed.get("parameters") else {
        return;
    };
    for key in [
        "parenthetical_content",
        "revision_of",
        "amendment_to",
        "adoption",
        "note",
    ] {
        if let Some(value) = parameters.get(key).and_then(extract_value) {
            match key {
                "parenthetical_content" => attributes.parenthetical_content = Some(value),
                "revision_of" => attributes.revision_of = Some(value),
                "amendment_to" => attributes.amendment_to = Some(value),
                "adoption" => attributes.adoption = Some(value),
                "note" => attributes.note = Some(value),
                _ => {}
            }
        }
    }
}

/// `draft_map_of`: the draft capture as a tree (arrays merge).
fn draft_map_of(draft: &Value) -> Tree {
    as_hash(draft)
}

/// `copublishedStructured`: the printed copublished number splits into the
/// index columns.
fn copublished_structured(identifier: &mut IeeeIdentifier, copublished_number: Option<&str>) {
    let Some(copublished_number) = copublished_number.filter(|number| !number.is_empty()) else {
        return;
    };
    static TRAILING_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"([-:])((?:19|20)\d\d)$"));
    static TOKENS: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^[^.\-]+|[.\-][^.\-]+"));

    let mut remainder = copublished_number.to_string();
    let mut year: Option<String> = None;
    let mut year_sep: Option<String> = None;
    if let Some(caps) = TRAILING_YEAR.captures(copublished_number) {
        year_sep = caps.get(1).map(|m| m.as_str().to_string());
        year = caps.get(2).map(|m| m.as_str().to_string());
        let tail_len = year_sep.as_ref().map(String::len).unwrap_or(0)
            + year.as_ref().map(String::len).unwrap_or(0);
        remainder = copublished_number[..copublished_number.len() - tail_len].to_string();
    }
    let tokens: Vec<String> = TOKENS
        .find_iter(&remainder)
        .map(|m| m.as_str().to_string())
        .collect();
    let mut parts: Vec<String> = Vec::new();
    let mut separators: Vec<String> = Vec::new();
    for token in tokens.iter().skip(1) {
        if token.is_empty() {
            continue;
        }
        parts.push(token[1..].to_string());
        separators.push(token[..1].to_string());
    }
    identifier.number = tokens.first().cloned();
    if !parts.is_empty() {
        identifier.parts = parts;
        identifier.separators = separators;
    }
    if let Some(year) = year {
        identifier.year = Some(year);
        if year_sep.as_deref() != Some("-") {
            identifier.year_sep = year_sep;
        }
    }
}
