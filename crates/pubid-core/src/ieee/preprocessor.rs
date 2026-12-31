//! The IEEE pre-parser and the parser's cleaning pipeline.
//!
//! Port of pubid-ts `flavors/ieee/preprocessor.ts` (itself the mirror of
//! the gem's `lib/pubid/ieee/pre_parser.rb` dispatch and
//! `Parser.parse`'s `normalize_*` stages), in the same order:
//!
//! - [`pre_parse`] decides the construction route (`aiee_simple`, the
//!   IEC/IEEE copublished form, the dual-publication splits, the
//!   adoption wrapper) and hands back the (possibly rewritten) input;
//! - [`preprocess_ieee`] runs the string-cleaning stages the artifact
//!   grammar expects (the relaton suffix repositioning, the revision
//!   notation, the joint-stage respellings, the paren rebalance, ...).

use std::sync::LazyLock;

use regex::Regex;

/// The construction route the pre-parser elected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dispatch {
    /// The plain route: one identifier through the artifact.
    Standard,
    /// An `AIEE …` line with no parenthetical: the AIEE sub-grammar.
    AieeSimple,
    /// An `IEC/IEEE …` line: the copublished wrapper.
    IecIeeeCopublished,
    /// Two designations split on `; `.
    DualSemicolon,
    /// A `(R1990) (Revision of …)` pair: the reaffirmation rides the id.
    DualReaffirmed,
    /// A `(R1955) (7 IRE …)` pair: the IEEE/IRE dual with a reaffirmation.
    DualIre,
    /// Two designations split on the second publisher token.
    DualSpaceSeparated,
    /// Two designations joined by a top-level ` and `.
    DualAnd,
    /// Two designations joined by ` & `.
    DualAmpersand,
    /// An `AIEE … (ASA …)` adoption.
    AieeAsaAdoption,
    /// An `… (ANSI …)`-shaped adoption.
    Adopted,
}

/// The adoption tails (pubid#981): the redline marker and the trailing
/// parenthetical clause after the adoption parenthetical.
#[derive(Debug, Clone, Default)]
pub struct AdoptionTail {
    /// A redline marker (` - Redline` / ` Redline`) trails the paren.
    pub redline: bool,
    /// A parenthetical clause after the adoption paren (`(Revision of …)`),
    /// read by the standard grammar in `build_adopted`.
    pub parenthetical: Option<String>,
}

/// The pre-parse result.
#[derive(Debug, Clone)]
pub struct PreParseResult {
    /// The elected route.
    pub dispatch: Dispatch,
    /// The (possibly rewritten) input the route parses.
    pub input: String,
    /// The split parts (the dual routes).
    pub parts: Vec<String>,
    /// The reaffirmation year the reaffirmed routes carry.
    pub reaffirmed: String,
    /// The adoption tail (the adopted route only).
    pub tail: AdoptionTail,
}

const PUBLISHERS: &[&str] = &[
    "IEEE", "AIEE", "ANSI", "ASA", "IEC", "ISO", "ASTM", "NACE", "NSF", "ASHRAE", "NCTA", "AESC",
];

const ADOPTION_PREFIXES: &[&str] = &[
    "ANSI", "ISO", "IEC", "IEEE", "AIEE", "IRE", "ASA", "ASTM", "CSA", "ASME", "NACE", "NSF",
    "ASHRAE", "NCTA", "AESC",
];

const NON_ADOPTION_KEYWORDS: &[&str] = &[
    "Revision",
    "Revison",
    "Amendment",
    "Corrigendum",
    "Corrigenda",
    "incorporates",
    "Incorporating",
    "Includes",
    "Incorporates",
    "Adoption",
    "Supplement",
    "Draft Amendment",
    "DRAFT Amendment",
    "Draft Revision",
    "Reaffirmation",
    "Redesignation",
    "redesignated as",
    "Supersedes",
    "Supercedes",
    "Includes",
    "Previously designated as",
    "Notebooks",
    "Standard Newspaper",
];

fn paren_depth(text: &str) -> i32 {
    text.chars()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        })
        .sum()
}

/// The first top-level (paren-depth-zero) occurrence of `marker`.
fn find_top_level_position(input: &str, marker: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (index, char) in input.char_indices() {
        match char {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 && input[index..].starts_with(marker) {
            return Some(index);
        }
    }
    None
}

fn find_top_level(input: &str, marker: &str) -> bool {
    find_top_level_position(input, marker).is_some()
}

fn publisher_regexes() -> &'static [Regex] {
    static RES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        PUBLISHERS
            .iter()
            .map(|publisher| {
                crate::regex_cache::cached_regex(&format!(
                    r"(?:^|\s)({})(?:\s|/)",
                    regex::escape(publisher)
                ))
            })
            .collect()
    });
    &RES
}

fn publisher_positions(input: &str) -> Vec<(usize, &'static str)> {
    let mut positions = Vec::new();
    for (regex, publisher) in publisher_regexes().iter().zip(PUBLISHERS) {
        for captures in regex.captures_iter(input) {
            let whole = captures.get(0).expect("whole match");
            let token = captures.get(1).expect("publisher token");
            let match_pos = whole.start() + whole.as_str().find(token.as_str()).unwrap_or(0);
            if paren_depth(&input[..match_pos]) > 0 {
                continue;
            }
            positions.push((match_pos, *publisher));
        }
    }
    positions.sort_by_key(|(pos, _)| *pos);
    positions
}

fn non_adoption_keyword_re() -> &'static Regex {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        let alternation = NON_ADOPTION_KEYWORDS
            .iter()
            .map(|keyword| regex::escape(keyword))
            .collect::<Vec<_>>()
            .join("|");
        crate::regex_cache::cached_regex(&format!(r"(?i)^\s*({alternation})"))
    });
    &RE
}

fn non_adoption_keyword(adoption_part: &str) -> bool {
    non_adoption_keyword_re().is_match(adoption_part)
}

fn adoption_prefix_res() -> &'static [Regex; 3] {
    static RES: LazyLock<[Regex; 3]> = LazyLock::new(|| {
        let prefixes = ADOPTION_PREFIXES.join("|");
        [
            crate::regex_cache::cached_regex(&format!(r"\b({prefixes})\s")),
            crate::regex_cache::cached_regex(&format!(r"^\s*({prefixes})\b")),
            crate::regex_cache::cached_regex(r"\bStd\s+\d+"),
        ]
    });
    &RES
}

fn adoption_pattern(input: &str) -> bool {
    if !input.contains('(') || !input.contains(')') {
        return false;
    }
    if input.starts_with("IEC/IEEE ") {
        return false;
    }
    let main_part = input.split('(').next().unwrap_or("").trim();
    let Some((start, end)) = first_paren_span(input) else {
        return false;
    };
    let adoption_part = &input[start + 1..end - 1];
    if main_part.is_empty() {
        return false;
    }
    // Only an empty tail, a redline marker or a parenthetical relationship
    // clause is an adoption tail (pubid#981). A corrigendum suffix riding
    // after the parenthetical ("… (IEEE P802.3bb)/Cor. 1") is a corrigendum
    // on a parenthetical-tagged base, not an adoption — the adoption split
    // would drop the suffix (pubid#963). Any other trailing text (/FOO) is
    // refused here too, so the standard route raises ParseError instead of
    // dropping it.
    if adoption_tail(&input[end..]).is_none() {
        return false;
    }
    if non_adoption_keyword(adoption_part) {
        return false;
    }
    let [prefix_space, prefix_head, std_number] = adoption_prefix_res();
    prefix_space.is_match(adoption_part)
        || prefix_head.is_match(adoption_part)
        || std_number.is_match(adoption_part)
}

/// Classify the text after the adoption parenthetical. `None` means the tail
/// is not an adoption tail (the caller refuses the adoption dispatch). Valid
/// tails: empty; a redline marker; a parenthetical clause (relationship
/// face, revision target or printed parenthetical), optionally followed by a
/// redline marker.
fn adoption_tail(tail: &str) -> Option<AdoptionTail> {
    let rest = tail.trim();
    if rest.is_empty() {
        return Some(AdoptionTail::default());
    }
    static REDLINE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)^(?:-\s*)?Redline$"));
    if REDLINE.is_match(rest) {
        return Some(AdoptionTail {
            redline: true,
            parenthetical: None,
        });
    }
    static RELATIONSHIP: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"(?i)^(\(.*\))(?:\s+(?:-\s*)?Redline)?$")
    });
    let captures = RELATIONSHIP.captures(rest)?;
    let full = captures.get(0)?.as_str();
    let parenthetical = captures.get(1)?.as_str().to_string();
    let redline = full.trim() != parenthetical;
    Some(AdoptionTail {
        redline,
        parenthetical: Some(parenthetical),
    })
}

/// The content of the first `(...)` group.
fn first_paren_group(input: &str) -> Option<&str> {
    let (start, end) = first_paren_span(input)?;
    Some(&input[start + 1..end - 1])
}

/// The byte span of the first `(...)` group (the parentheses included).
fn first_paren_span(input: &str) -> Option<(usize, usize)> {
    static RE: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"\([^)]+\)"));
    RE.find(input).map(|m| (m.start(), m.end()))
}

fn dual_reaffirmed_res() -> &'static [Regex; 2] {
    static RES: LazyLock<[Regex; 2]> = LazyLock::new(|| {
        [
            crate::regex_cache::cached_regex(r"\(R(\d{4})\)\s*\(Revision of ([^)]+)\)"),
            crate::regex_cache::cached_regex(r"\(Reaffirmed\s+(\d{4})\)\s*\(Revision of ([^)]+)\)"),
        ]
    });
    &RES
}

fn detect_dispatch(input: &str) -> Option<Dispatch> {
    if input.starts_with("AIEE ") && !input.contains('(') {
        return Some(Dispatch::AieeSimple);
    }
    if input.starts_with("IEC/IEEE ") {
        return Some(Dispatch::IecIeeeCopublished);
    }
    if input.contains("; ") {
        return Some(Dispatch::DualSemicolon);
    }
    if dual_reaffirmed_res().iter().any(|re| re.is_match(input)) {
        return Some(Dispatch::DualReaffirmed);
    }
    static DUAL_IRE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\(R\d{4}\)\s*\((\d+\s+IRE[^)]+)\)"));
    if DUAL_IRE.is_match(input) {
        return Some(Dispatch::DualIre);
    }
    let positions = publisher_positions(input);
    if positions.len() >= 2 {
        let between = &input[positions[0].0..positions[1].0];
        if !between.contains('/') && !between.contains(" and ") && !between.contains(" & ") {
            return Some(Dispatch::DualSpaceSeparated);
        }
    }
    if input.contains(" and ") && find_top_level(input, " and ") {
        return Some(Dispatch::DualAnd);
    }
    if input.contains(" & ") && find_top_level(input, " & ") {
        return Some(Dispatch::DualAmpersand);
    }
    static AIEE_HEAD: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^AIEE\s+"));
    if AIEE_HEAD.is_match(input) && input.contains('(') && input.contains("ASA") {
        return Some(Dispatch::AieeAsaAdoption);
    }
    if adoption_pattern(input) {
        return Some(Dispatch::Adopted);
    }
    None
}

/// The `(\d{4}), Std ` → `(\d{4}) and IEEE Std ` rewrite the dual
/// routes read.
fn comma_dual(input: &str) -> String {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d{4}),\s+Std\s"));
    RE.replace(input, "$1 and IEEE Std ").into_owned()
}

fn standard_result(input: &str) -> PreParseResult {
    PreParseResult {
        dispatch: Dispatch::Standard,
        input: input.to_string(),
        parts: Vec::new(),
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_dual_semicolon(input: &str) -> PreParseResult {
    let parts: Vec<&str> = input.split("; ").collect();
    if parts.len() != 2 {
        return standard_result(input);
    }
    PreParseResult {
        dispatch: Dispatch::DualSemicolon,
        input: input.to_string(),
        parts: vec![parts[0].trim().to_string(), parts[1].trim().to_string()],
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_dual_reaffirmed(input: &str) -> PreParseResult {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"\((?:R|Reaffirmed\s+)(\d{4})\)\s*\(Revision of ([^)]+)\)",
        )
    });
    let Some(captures) = RE.captures(input) else {
        return standard_result(input);
    };
    let reaffirmed = captures
        .get(1)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();
    let rewritten = RE.replace(input, "(Revision of $2)").into_owned();
    PreParseResult {
        dispatch: Dispatch::DualReaffirmed,
        input: rewritten,
        parts: Vec::new(),
        reaffirmed,
        tail: AdoptionTail::default(),
    }
}

fn build_dual_ire(input: &str) -> PreParseResult {
    let main_part = input.split(" (R").next().unwrap_or("").trim().to_string();
    static REAFFIRMED: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\(R(\d{4})\)"));
    static IRE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\((\d+\s+IRE[^)]+)\)"));
    let Some(reaffirmed) = REAFFIRMED
        .captures(input)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_string())
    else {
        return standard_result(input);
    };
    let Some(ire) = IRE
        .captures(input)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_string())
    else {
        return standard_result(input);
    };
    if main_part.is_empty() {
        return standard_result(input);
    }
    PreParseResult {
        dispatch: Dispatch::DualIre,
        input: input.to_string(),
        parts: vec![main_part, ire],
        reaffirmed,
        tail: AdoptionTail::default(),
    }
}

fn build_dual_space_separated(input: &str) -> PreParseResult {
    let positions = publisher_positions(input);
    if positions.len() < 2 {
        return standard_result(input);
    }
    let between = &input[positions[0].0..positions[1].0];
    if between.contains('/') || between.contains(" and ") {
        return standard_result(input);
    }
    let mut split_pos = positions[1].0;
    while split_pos > 0 && input.as_bytes().get(split_pos.wrapping_sub(1)) == Some(&b' ') {
        split_pos -= 1;
    }
    PreParseResult {
        dispatch: Dispatch::DualSpaceSeparated,
        input: input.to_string(),
        parts: vec![
            input[..split_pos].trim().to_string(),
            input[split_pos..].trim().to_string(),
        ],
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_dual_and(input: &str) -> PreParseResult {
    let Some(position) = find_top_level_position(input, " and ") else {
        return standard_result(input);
    };
    PreParseResult {
        dispatch: Dispatch::DualAnd,
        input: input.to_string(),
        parts: vec![
            input[..position].trim().to_string(),
            input[position + 5..].trim().to_string(),
        ],
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_dual_ampersand(input: &str) -> PreParseResult {
    let parts: Vec<&str> = input.split(" & ").collect();
    if parts.len() != 2 {
        return standard_result(input);
    }
    PreParseResult {
        dispatch: Dispatch::DualAmpersand,
        input: input.to_string(),
        parts: vec![parts[0].trim().to_string(), parts[1].trim().to_string()],
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_aiee_asa_adoption(input: &str) -> PreParseResult {
    static ASA: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\((ASA[^)]+)\)"));
    let main_part = input.split('(').next().unwrap_or("").trim().to_string();
    let Some(adoption) = ASA
        .captures(input)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_string())
    else {
        return standard_result(input);
    };
    if main_part.is_empty() {
        return standard_result(input);
    }
    PreParseResult {
        dispatch: Dispatch::AieeAsaAdoption,
        input: input.to_string(),
        parts: vec![main_part, adoption],
        reaffirmed: String::new(),
        tail: AdoptionTail::default(),
    }
}

fn build_adopted(input: &str) -> PreParseResult {
    let main_part = input.split('(').next().unwrap_or("").trim().to_string();
    let Some((_, end)) = first_paren_span(input) else {
        return standard_result(input);
    };
    let Some(adoption_part) = first_paren_group(input).map(str::to_string) else {
        return standard_result(input);
    };
    if main_part.is_empty() {
        return standard_result(input);
    }
    let Some(tail) = adoption_tail(&input[end..]) else {
        return standard_result(input);
    };
    PreParseResult {
        dispatch: Dispatch::Adopted,
        input: input.to_string(),
        parts: vec![main_part, adoption_part],
        reaffirmed: String::new(),
        tail,
    }
}

/// `preParse(input)`: the dispatch decision and its split parts.
pub fn pre_parse(input: &str) -> PreParseResult {
    let comma_dual = comma_dual(input);
    match detect_dispatch(&comma_dual) {
        Some(Dispatch::AieeSimple) => PreParseResult {
            dispatch: Dispatch::AieeSimple,
            input: comma_dual,
            parts: Vec::new(),
            reaffirmed: String::new(),
            tail: AdoptionTail::default(),
        },
        Some(Dispatch::IecIeeeCopublished) => PreParseResult {
            dispatch: Dispatch::IecIeeeCopublished,
            input: comma_dual,
            parts: Vec::new(),
            reaffirmed: String::new(),
            tail: AdoptionTail::default(),
        },
        Some(Dispatch::DualSemicolon) => build_dual_semicolon(&comma_dual),
        Some(Dispatch::DualReaffirmed) => build_dual_reaffirmed(&comma_dual),
        Some(Dispatch::DualIre) => build_dual_ire(&comma_dual),
        Some(Dispatch::DualSpaceSeparated) => build_dual_space_separated(&comma_dual),
        Some(Dispatch::DualAnd) => build_dual_and(&comma_dual),
        Some(Dispatch::DualAmpersand) => build_dual_ampersand(&comma_dual),
        Some(Dispatch::AieeAsaAdoption) => build_aiee_asa_adoption(&comma_dual),
        Some(Dispatch::Adopted) => build_adopted(&comma_dual),
        _ => standard_result(&comma_dual),
    }
}

// ---------------------------------------------------------------------------
// suffix / revision / joint-stage normalization (parser.rb)
// ---------------------------------------------------------------------------

/// A first-occurrence regex replace that hands the input back untouched
/// when the pattern does not match: the cleaning pipeline runs ~100
/// stages per row, so a stage that copied the string before checking the
/// pattern was the per-parse allocation floor of the ieee lane.
fn replace_first(input: String, regex: &Regex, replacement: &str) -> String {
    if !regex.is_match(&input) {
        return input;
    }
    regex.replace(&input, replacement).into_owned()
}

fn replace_all(input: String, regex: &Regex, replacement: &str) -> String {
    if !regex.is_match(&input) {
        return input;
    }
    regex.replace_all(&input, replacement).into_owned()
}

fn replace_all_with(
    input: String,
    regex: &Regex,
    render: impl Fn(&regex::Captures) -> String,
) -> String {
    if !regex.is_match(&input) {
        return input;
    }
    regex.replace_all(&input, render).into_owned()
}

/// A literal `String#replace` with the same no-match fast path.
fn replace_literal(input: String, from: &str, to: &str) -> String {
    if !input.contains(from) {
        return input;
    }
    input.replace(from, to)
}

/// Replace every `needle` not followed by `forbidden` (the JS `(?!…)`
/// lookahead the regex crate cannot spell).
fn replace_not_followed(input: String, needle: &str, replacement: &str, forbidden: char) -> String {
    if !input.contains(needle) {
        return input;
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input.as_str();
    while let Some(index) = rest.find(needle) {
        let (head, tail) = rest.split_at(index);
        out.push_str(head);
        let after = &tail[needle.len()..];
        if after.starts_with(forbidden) {
            out.push_str(needle);
        } else {
            out.push_str(replacement);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn normalize_relaton_suffixes(input: String) -> String {
    static COMBINED: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^(.*?)/D-([0-9A-Za-z.+]*)/R-([0-9A-Za-z]+)(?:-((?:19|20)\d\d)(?:-(0[1-9]|1[0-2]))?)?$",
        )
    });
    static REVISION: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^(.*?)/R-([0-9A-Za-z]+)(?:-((?:19|20)\d\d))?$")
    });
    if !COMBINED.is_match(&input) && !REVISION.is_match(&input) {
        return input;
    }

    let mut cleaned = input;
    // Combined draft + revision and the empty-draft revision-only form.
    if let Some(captures) = COMBINED.captures(&cleaned) {
        let group = |n: usize| captures.get(n).map(|m| m.as_str().to_string());
        let date = match group(4) {
            Some(year) => match group(5) {
                Some(month) => format!("-{year}-{month}"),
                None => format!("-{year}"),
            },
            None => String::new(),
        };
        let draft_part = match group(2) {
            Some(draft) if !draft.is_empty() => format!("/D{draft}"),
            _ => String::new(),
        };
        cleaned = format!(
            "{}{date}{draft_part}/R-{}",
            group(1).unwrap_or_default(),
            group(3).unwrap_or_default()
        );
    }
    // /R-N revisions: reposition a trailing year onto the number.
    if let Some(captures) = REVISION.captures(&cleaned) {
        let group = |n: usize| captures.get(n).map(|m| m.as_str().to_string());
        let head = match group(3) {
            Some(year) => format!("{}-{year}", group(1).unwrap_or_default()),
            None => group(1).unwrap_or_default(),
        };
        cleaned = format!("{head}/R-{}", group(2).unwrap_or_default());
    }
    cleaned
}

/// The month-name → zero-padded month table of the corrigendum reorder.
fn cor_month(mon: &str) -> Option<&'static str> {
    const MONTHS: &[(&str, &str)] = &[
        ("January", "01"),
        ("February", "02"),
        ("March", "03"),
        ("April", "04"),
        ("May", "05"),
        ("June", "06"),
        ("July", "07"),
        ("August", "08"),
        ("September", "09"),
        ("Sept", "09"),
        ("October", "10"),
        ("November", "11"),
        ("December", "12"),
        ("Jan", "01"),
        ("Feb", "02"),
        ("Mar", "03"),
        ("Apr", "04"),
        ("Jun", "06"),
        ("Jul", "07"),
        ("Aug", "08"),
        ("Sep", "09"),
        ("Oct", "10"),
        ("Nov", "11"),
        ("Dec", "12"),
    ];
    let mut chars = mon.chars();
    let capitalized = match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    };
    MONTHS
        .iter()
        .find(|(month, _)| *month == capitalized)
        .map(|(_, number)| *number)
}

fn normalize_revision_notation(input: String) -> String {
    static REV_BEFORE_SEP: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(REV|Rev|rev)[.\-]([A-Za-z])"));
    static DIGIT_REV: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)(REV|Rev|rev)"));
    static CSA_DRAFT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"IEEE/CSA Draft (P[A-Z0-9])"));
    static JOINT_DRAFT: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"((?:IEEE|ISO|IEC)(?:/(?:IEEE|ISO|IEC|CSA))+)\s+Draft\s+(P[A-Z0-9][A-Z0-9.-]*/D=[A-Z])",
        )
    });
    static DOUBLE_SLASH: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(IEEE|ISO|IEC)//"));
    static COR_DRAFT_SLASH: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"/Cor(?:rigendum)? (\d+(?:-[0-9xX]{4})?)/(D[A-Z0-9][^,]*), ([A-Za-z]+) (\d{4})",
        )
    });
    static COR_DRAFT_COMMA: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"/Cor(?:rigendum)? (\d+), (D[A-Z0-9][^,]*), ([A-Za-z]+) (\d{4})",
        )
    });

    let mut cleaned = input;
    // The glue-normalizing rewrites (parser.rb): a "REV.x"/"REV-x"
    // after-word separator and a digit-glued "2rev1" normalize to a
    // spaced boundary; the render keeps the glued face.
    cleaned = replace_all(cleaned, &REV_BEFORE_SEP, "$1$2");
    cleaned = replace_all(cleaned, &DIGIT_REV, "$1 $2");
    // The joint IEEE/CSA catalogue spells the type word before the
    // project number: the P already carries the project semantics.
    cleaned = replace_all(cleaned, &CSA_DRAFT, "IEEE/CSA $1");
    cleaned = replace_all(cleaned, &JOINT_DRAFT, "$1 $2");
    cleaned = replace_all(cleaned, &DOUBLE_SLASH, "$1/");
    cleaned = replace_all(cleaned, &REV_BEFORE_SEP, "$1$2");
    cleaned = replace_all(cleaned, &DIGIT_REV, "$1 $2");
    // The corrigendum's own draft rides before the ordinal in the house
    // order, with the draft's date glued -YYYY-MM.
    cleaned = replace_all_with(cleaned, &COR_DRAFT_SLASH, |captures| {
        let whole = captures.get(0).map(|m| m.as_str()).unwrap_or("");
        let cor = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let draft = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        let mon = captures.get(3).map(|m| m.as_str()).unwrap_or("");
        let year = captures.get(4).map(|m| m.as_str()).unwrap_or("");
        match cor_month(mon) {
            Some(month) => format!("/{draft}-{year}-{month}/Cor. {cor}"),
            None => whole.to_string(),
        }
    });
    cleaned = replace_all_with(cleaned, &COR_DRAFT_COMMA, |captures| {
        let whole = captures.get(0).map(|m| m.as_str()).unwrap_or("");
        let cor = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let draft = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        let mon = captures.get(3).map(|m| m.as_str()).unwrap_or("");
        let year = captures.get(4).map(|m| m.as_str()).unwrap_or("");
        match cor_month(mon) {
            Some(month) => format!("/{draft}-{year}-{month}/Cor. {cor}"),
            None => whole.to_string(),
        }
    });
    // The corrigendum suffix rides after the base's parenthetical in the
    // rendered face ("IEEE Unapproved P802.3-2008/D2.0-2009-07
    // (IEEE P802.3bb)/Cor. 1"): the grammar reads a parenthetical as the
    // base's parenthetical_content only after the corrigendum clause, so
    // re-spell the suffix before it — the shape the raw spelling's
    // UpdateCodes rewrite already produces (pubid#963).
    static COR_PARENTHETICAL_TAIL: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\s*(\([^()]+\))\s*(/Cor(?:rigendum|\.)?\s*\d[^()]*)$")
    });
    cleaned = replace_all(cleaned, &COR_PARENTHETICAL_TAIL, "$2 $1");
    cleaned
}

/// The stage-month table of the joint-stage respellings.
fn stage_month(mon: &str) -> Option<&'static str> {
    cor_month(mon)
}

fn normalize_joint_stage_spellings(input: String) -> String {
    static THREE_WAY_E: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO)\s+[^()]+?[^()\s])\(E\)$",
        )
    });
    static STAGE_FIRST_COMMA: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:IEC/IEEE|IEEE/IEC)\s+(?:FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)\s+P\d+(?:-\d+)+),\s+\d{4}$",
        )
    });
    static IEEE_LED_DASH_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^(IEEE(?:/(?:IEEE|ISO|IEC)){2,})\s+(P[A-Z0-9][A-Z0-9.-]*?)[-_](FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)(\d*),\s+([A-Za-z]+)\s+(\d{4})$",
        )
    });
    static GLUED_MONTH_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:IEEE|ISO|IEC)(?:/(?:IEEE|ISO|IEC))*\s+(?:Draft\s+)?P?[A-Z0-9][A-Z0-9.-]*/)(FDIS|FCD|CDV|DIS|CD|WD|PWI|NP)_([A-Za-z]+),?\s+(\d{4})$",
        )
    });
    static DASH_STAGE_WITH_PART: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))P?(\d+)-(FDIS|DIS|CDV|CD|WD)(\d*)-(\d+(?:\.\d+)*)((?:, [A-Za-z]+ \d{4})?)$",
        )
    });

    static DRAFT_SLASH_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?)/(D[\d.]+)/ ?(FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP)\b",
        )
    });
    static SLASH_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?)/ (FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP)(,? (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec)[a-z]* \d{4}|$|-\d{4}(?:-\d\d)?)",
        )
    });
    static SLASH_STAGE_YEAR: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?)/(FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP) (\d{4})\b",
        )
    });
    static SPACE_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?) (FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP)(,? (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec)[a-z]* \d{4}|$|-\d{4}(?:-\d\d)?)",
        )
    });
    static SPACE_STAGE_DRAFT: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?) (FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP) (D\d+)\b",
        )
    });
    static SLASH_STAGE_DASH_DATE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(P?\d+(?:[.-]\d+)?)/ ?(FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP)(-(?:19|20)\d\d(?:-\d\d)?)",
        )
    });
    static STAGE_FIRST_DRAFT: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^((?:ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)(?:/ ?| ))(FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP) (P?\d+(?:[.-]\d+))?/? ?(D\d+)\b",
        )
    });

    let mut cleaned = input;
    // The three-way ISO-led list glues the language marker to the year:
    // re-spell the spaced boundary.
    cleaned = replace_first(cleaned, &THREE_WAY_E, "$1 (E)");
    // The stage-first joint draft's dash part carries a bare comma year:
    // drop the non-identity year.
    cleaned = replace_first(cleaned, &STAGE_FIRST_COMMA, "$1");
    // The IEEE-led joint list's dash/underscore stage tail carries a
    // month-name date: re-spell the stage as the D= designator.
    cleaned = replace_first_with(cleaned, &IEEE_LED_DASH_STAGE, |captures| {
        let whole = captures.get(0).map(|m| m.as_str()).unwrap_or("");
        let pubs = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let number = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        let stage = captures.get(3).map(|m| m.as_str()).unwrap_or("");
        let iter = captures.get(4).map(|m| m.as_str()).unwrap_or("");
        let mon = captures.get(5).map(|m| m.as_str()).unwrap_or("");
        let year = captures.get(6).map(|m| m.as_str()).unwrap_or("");
        match stage_month(mon) {
            Some(month) => format!("{pubs} {number}/D={stage}{iter}-{year}{month}"),
            None => whole.to_string(),
        }
    });
    // The crawl glues the month onto the stage after the code's slash.
    cleaned = replace_first_with(cleaned, &GLUED_MONTH_STAGE, |captures| {
        let whole = captures.get(0).map(|m| m.as_str()).unwrap_or("");
        let head = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let stage = captures.get(2).map(|m| m.as_str()).unwrap_or("");
        let mon = captures.get(3).map(|m| m.as_str()).unwrap_or("");
        let year = captures.get(4).map(|m| m.as_str()).unwrap_or("");
        match stage_month(mon) {
            Some(month) => format!("{head}D={stage}-{year}{month}"),
            None => whole.to_string(),
        }
    });
    cleaned = replace_first(cleaned, &DRAFT_SLASH_STAGE, "$1$4 $2/$3");
    cleaned = replace_first(cleaned, &SLASH_STAGE, "$1$3 $2$4");
    cleaned = replace_first(cleaned, &SLASH_STAGE_YEAR, "$1$3 $2-$4");
    cleaned = replace_first(cleaned, &SPACE_STAGE, "$1$3 $2$4");
    cleaned = replace_first(cleaned, &SPACE_STAGE_DRAFT, "$1$3 $2/$4");
    cleaned = replace_first(cleaned, &SLASH_STAGE_DASH_DATE, "$1$3 $2$4");
    cleaned = replace_first(cleaned, &STAGE_FIRST_DRAFT, "$1$2 $3/$4");
    cleaned = replace_first(cleaned, &DASH_STAGE_WITH_PART, "$1$3$4 P$2.$5$6");
    cleaned
}

/// `String.replace` with a callback, first occurrence.
fn replace_first_with(
    input: String,
    regex: &Regex,
    render: impl Fn(&regex::Captures) -> String,
) -> String {
    if !regex.is_match(&input) {
        return input;
    }
    regex.replace(&input, render).into_owned()
}

/// The Parser.parse cleaning pipeline, in Ruby order.
pub fn preprocess_ieee(input: &str) -> String {
    static PDF: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\.pdf$"));
    static WS: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"\s+"));
    static JOINT_HEAD: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"\b(ISO/IEC/IEEE|IEEE/ISO/IEC|IEEE/IEC/ISO|ISO/IEEE|IEC/IEEE|IEEE/IEC|ISO/IEC)/ ?(FDIS|FCD|CDV|DIS\d?|CD\d?|WD|PWI|NP)\b",
        )
    });
    static SPACE_DASH_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)\s+-(\d{4})\b"));
    static DASH_SPACE_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)-\s+(\d{4})\b"));
    static BANG_IEEE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^!IEEE "));
    static DOT_SPACE_DOT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d+\.\d+)\s+(\d+\.)"));
    static ONE_TWO_THREE_DIGITS: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\b(1|2)\s+(\d{3})\b"));
    static EIGHT_O_TWO: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE/ISO/IEC\s+(8802[\w.-]+)"));
    static IEC_IEEE_SEMI: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"(IEC\s+\d+(?:-\d+)?(?::\d{4})?(?:\s+(?:First\s+)?[Ee]dition\s+\d+(?:\.\d+)?\s+\d{4}-\d{2})?)\s+(IEEE\s+Std\s+\S+|IEEE\s+\S+)",
        )
    });
    static IEC_EDITION_HEAD: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"^(IEC\s+\d+(?:-\d+)?):\d{4}(\s+(?:First\s+)?[Ee]dition\s+\d+(?:\.\d+)?\s+\d{4}-\d{2})",
        )
    });
    static NINETEEN_SIXTY_NINE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\b19969\b"));
    static YEAR_COMMA_THREE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d{4}),(\d{3})"));
    static I99O: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"\bI99O\b"));
    static EEE: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"^EEE "));
    static I_EEE: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"^I EEE "));
    static LEEE: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"^lEEE "));
    static COMMA_STANDARD: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r",\s*Standard\s*$"));
    static TRAILING_PUNCT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"[,:]\s*$"));
    static AND_IEEE_STD: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r",\s+and\s+IEEE\s+Std\s"));
    static DIGIT_SPACE_YEAR_PAREN: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)\s+(\d{4})(\s*\(|\s*$)"));
    static SPACE_MINUS_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\s+-\s+(\d{4})\b"));
    static IEEE_NO_DOT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+No\.\s*"));
    static IEEE_NO: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+No\s"));
    static SPACE_SLASH: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\s+/"));
    static COMMA_YEAR_EDITION: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r",\s+(\d{4})\s+Edition"));
    static ISO_IEC_DIGIT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(ISO/IEC)(\d)"));
    static IEEE_STD_ANSI_IEEE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+Std\s+(ANSI/IEEE)"));
    static SEMI_UPPER: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r";\s+[A-Z]{2,}"));
    static SEMI_TAIL: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r";\s+([A-Z][^;]+)$"));
    static EDN_REAFF: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r",\s+(\d{4})\s+Edn\.\s+\(Reaff\s+(\d{4})\)")
    });
    static EDN_REAFF_BARE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"(\d{4})\s+Edn\.\s+\(Reaff\s+(\d{4})\)")
    });
    static REAFFIRMED_IRE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"\(Reaffirmed\s+(\d{4}),\s+(\d+\s+IRE[^)]+)\)")
    });
    static YEAR_ANSI: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d{4})/ANSI\s+([^(]+)(\s*\(|$)"));
    static ISO_IEC_TR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(ISO/IEC\s+TR)(\d)"));
    static STAD: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"\bStad\b"));
    static LOWER_STD: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\b(IEEE|ANSI|AIEE)\s+std\b"));
    static LEADING_DRAFT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(\d+[-.]\d+)/D\d+"));
    static AMMENDED: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(?i)\bammended\b"));
    static INT_COR_DOT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\/INT|\/Cor\s+\d+-\d{4})\."));
    static INT_EDITION: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"(\/INT),\s+([A-Z][a-z]+)\s+(\d{4})\s+Edition")
    });
    static TRAILING_ED: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\s+Ed\.\s*$"));
    static STD_DOT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"\bStd\.\s+"));
    static STANDARD_FOR: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"(\d{4})(\s+\([^)]+\))?\s+-\s+IEEE\s+Standard\s+for.*$")
    });
    static IEEE_PC: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+PC(\d)"));
    static IEEE_UNAPPROVED_PC: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEEE\s+Unapproved\s+Draft\s+Std\s+PC(\d)")
    });
    static IEEE_P_AND_ASHRAE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+P(\d+)\s+and\s+ASHRAE"));
    static ISO_IEC_DATED: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(ISO/IEC \d+[-.]\d+-\d{4}):.*$"));
    static ISO_IEC_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(ISO/IEC \d+-\d{4}):.*$"));
    static ISO_IEC_COLON_A: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(ISO/IEC \d+[-.]\d*)\s*:\s*(\d{4})"));
    static ISO_IEC_COLON_B: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(ISO/IEC \d+)\s*:\s*(\d{4})"));
    static IEC_IEEE_UNDERSCORE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(IEC/IEEE P[\w.-]+)_D"));
    static IEEE_IEEE_SPACE_D: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(IEEE/IEC P[\w.-]+)\s+D(\d)"));
    static IEEE_IEEE_STAGE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^(IEEE/IEC P[\w.-]+)\s+(CDV|FDIS|CD|DIS|ED\d)")
    });
    static ISO_SPACE_IEEE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^ISO\s+/IEC/IEEE"));
    static ISO_SPACE_IEC: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^ISO\s+/IEC"));
    static IS0: LazyLock<Regex> = LazyLock::new(|| crate::regex_cache::cached_regex(r"^IS0/"));
    static IEEE_DASH_P: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE-P(\d+)-(\d+)-DIS-(.*)"));
    static CSA_DRAFT_NUM: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEEE/CSA\s+(P[\d.]+)/([\d.]+)/D(\d+)")
    });
    static APPROVED_DRAFT_P: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEEE\s+Approved\s+Draft\s+Std\s+(P\d)")
    });
    static APPROVED_DRAFT_SLASH: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^(IEEE Approved Draft Std P[\w.-]+)\s+/\s*D")
    });
    static AIEE_NO_DOT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^AIEE\s+No\.\s*(\d)"));
    static AIEE_NO_LOWER: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^AIEE\s+no\s"));
    static AIEE_STD_NO: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^AIEE\s+Std\s+No\.\s*"));
    static IEEE_PSI: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEEE\s+PSI\s+(\d)"));
    static IEEE_IEEE_PC_UNDERSCORE: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(IEEE/IEC P[\d.-]+/PC[\d.]+)_D"));
    static IEC_P_IEEE_PC: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEC\s+(P[\d.-]+)/IEEE\s+(PC[\d.]+)_D")
    });
    static IEC_IEC_P: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^IEC/IEC\s+(P\d)"));
    static NACE_IEEE: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^(NACE\s+SP\d+-\d+)/(IEEE\s+Std\s+\d+-\d+)$")
    });
    static LEADING_PC: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^PC(\d)"));
    static TWO_DIGIT_DRAFT: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEEE\s+(P[\d.-]+)/(\d{2}),\s+([A-Za-z]+)\s+(\d{4})$")
    });
    static DRAFT_GLUED_MONTH: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^(IEEE\s+C?\d[\d.]*/D\d+)([A-Z][a-z]+\s+\d{4})")
    });
    static ANSI_IEEE_STD_COLON: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^(ANSI/IEEE Std):\s+.*$"));
    static IEEE_IEC_EDITION: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(
            r"(?i)^(IEEE\s+[\d.]+)\s+(IEC\s+\d+[-\d]*\s+.*edition\s+\d{4}-\d{2})$",
        )
    });
    static IEEE_NO_ASA: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r"^IEEE\s+No\s+(\d+-\d+)\s+/\s+ASA\s+(.*)")
    });

    let mut cleaned = input.to_string();
    cleaned = replace_first(cleaned, &PDF, "");
    cleaned = replace_all(cleaned, &WS, " ");
    cleaned = replace_all(cleaned, &JOINT_HEAD, "$1 $2");
    cleaned = normalize_revision_notation(cleaned);
    cleaned = normalize_relaton_suffixes(cleaned);
    cleaned = replace_all(cleaned, &SPACE_DASH_YEAR, "$1-$2");
    cleaned = replace_all(cleaned, &DASH_SPACE_YEAR, "$1-$2");
    cleaned = replace_not_followed(cleaned, "&#x2013;", "-", '-');
    cleaned = replace_literal(cleaned, "&#x2013;-", "-");
    cleaned = replace_first(cleaned, &BANG_IEEE, "IEEE ");
    cleaned = replace_literal(cleaned, "IEEE/ ASTM", "IEEE/ASTM");
    cleaned = replace_literal(cleaned, "&#x2122;", "\u{2122}");
    cleaned = replace_literal(cleaned, "&#x2019;", "'");
    cleaned = replace_literal(cleaned, "&amp;amp;", "&");
    cleaned = replace_literal(cleaned, "&amp;", "&");
    // The "P&V" print tail is NOT parenthesized: the artifact captures it
    // and the builder discards it.
    cleaned = replace_all(cleaned, &DOT_SPACE_DOT, "$1$2");
    cleaned = replace_all(cleaned, &ONE_TWO_THREE_DIGITS, "$1$2");
    // The 8802-family IEEE-led joint prefix reorders to the ISO/IEC/IEEE
    // label.
    cleaned = replace_first(cleaned, &EIGHT_O_TWO, "ISO/IEC/IEEE $1");
    cleaned = normalize_joint_stage_spellings(cleaned);
    cleaned = replace_all(cleaned, &IEC_IEEE_SEMI, "$1; $2");
    cleaned = replace_first(cleaned, &IEC_EDITION_HEAD, "$1$2");
    // The IEEE trademark mark (™ / ®) is round-trippable: the grammar
    // captures it after the number (and at the trailing positions) and the
    // builder stores `trademark: true`; the renderer prints the symbol the
    // fixed list gives the number. Do not strip it here.
    cleaned = replace_all(cleaned, &NINETEEN_SIXTY_NINE, "1969");
    cleaned = replace_all(cleaned, &YEAR_COMMA_THREE, "$1, $2");
    cleaned = replace_literal(cleaned, "/lNT", "/INT");
    cleaned = replace_literal(cleaned, ".l/", ".1/");
    cleaned = replace_all(cleaned, &I99O, "1990");
    cleaned = replace_first(cleaned, &EEE, "IEEE ");
    cleaned = replace_first(cleaned, &I_EEE, "IEEE ");
    cleaned = replace_first(cleaned, &LEEE, "IEEE ");
    {
        let open = cleaned.matches('(').count() as i32;
        let close = cleaned.matches(')').count() as i32;
        if open == close + 1 && !cleaned.ends_with(')') {
            cleaned.push(')');
        }
    }
    cleaned = replace_first(cleaned, &COMMA_STANDARD, "");
    cleaned = replace_first(cleaned, &TRAILING_PUNCT, "");
    cleaned = replace_first(cleaned, &AND_IEEE_STD, " and ");
    {
        let open = cleaned.matches('(').count() as i32;
        let close = cleaned.matches(')').count() as i32;
        if open > close {
            cleaned.push_str(&")".repeat((open - close) as usize));
        } else if close > open {
            let extra = (close - open) as usize;
            if cleaned.len() >= extra && cleaned.ends_with(&")".repeat(extra)) {
                cleaned.truncate(cleaned.len() - extra);
            }
        }
    }
    cleaned = replace_all(cleaned, &DIGIT_SPACE_YEAR_PAREN, "$1-$2$3");
    cleaned = replace_all(cleaned, &SPACE_MINUS_YEAR, "-$1");
    cleaned = ieee_std_insertion(cleaned);
    cleaned = replace_first(cleaned, &IEEE_NO_DOT, "IEEE Std ");
    cleaned = replace_first(cleaned, &IEEE_NO, "IEEE Std ");
    cleaned = replace_all(cleaned, &SPACE_SLASH, "/");
    cleaned = replace_first(cleaned, &COMMA_YEAR_EDITION, "-$1");
    cleaned = replace_all(cleaned, &ISO_IEC_DIGIT, "$1 $2");
    cleaned = replace_first(cleaned, &IEEE_STD_ANSI_IEEE, "$1 Std");
    if SEMI_UPPER.is_match(&cleaned) {
        cleaned = replace_first(cleaned, &SEMI_TAIL, " ($1)");
    }
    cleaned = replace_all(cleaned, &EDN_REAFF, "-$1 (R$2)");
    cleaned = replace_all(cleaned, &EDN_REAFF_BARE, "$1 (R$2");
    cleaned = replace_all(cleaned, &REAFFIRMED_IRE, "(R$1) ($2)");
    cleaned = replace_all(cleaned, &YEAR_ANSI, "$1 (ANSI $2)$3");
    cleaned = replace_all(cleaned, &ISO_IEC_TR, "$1 $2");
    cleaned = replace_all(cleaned, &STAD, "Std");
    cleaned = replace_all(cleaned, &LOWER_STD, "$1 Std");
    cleaned = replace_literal(cleaned, "(TM)", "");
    if LEADING_DRAFT.is_match(&cleaned) {
        cleaned = format!("IEEE P{cleaned}");
    }
    cleaned = replace_literal(cleaned, "Proposed Revision of", "Revision of");
    cleaned = replace_all(cleaned, &AMMENDED, "amended");
    cleaned = replace_all(cleaned, &INT_COR_DOT, "$1");
    cleaned = replace_first(cleaned, &INT_EDITION, "$1, $2 $3");
    cleaned = replace_first(cleaned, &TRAILING_ED, "");
    cleaned = replace_all(cleaned, &STD_DOT, "Std ");
    cleaned = replace_first(cleaned, &STANDARD_FOR, "$1$2");
    cleaned = replace_first(cleaned, &IEEE_PC, "IEEE Std PC$1");
    cleaned = replace_first(
        cleaned,
        &IEEE_UNAPPROVED_PC,
        "IEEE Unapproved Draft Std PC$1",
    );
    cleaned = replace_first(cleaned, &IEEE_P_AND_ASHRAE, "IEEE Std P$1 and ASHRAE");
    cleaned = replace_first(cleaned, &ISO_IEC_DATED, "$1");
    cleaned = replace_first(cleaned, &ISO_IEC_YEAR, "$1");
    cleaned = replace_first(cleaned, &ISO_IEC_COLON_A, "$1:$2");
    cleaned = replace_first(cleaned, &ISO_IEC_COLON_B, "$1:$2");
    cleaned = replace_first(cleaned, &IEC_IEEE_UNDERSCORE, "$1/D");
    // The printed publisher order is identity (pubid#469): no
    // IEEE/ISO/IEC or IEEE/IEC/ISO rewrites.
    cleaned = replace_first(cleaned, &IEEE_IEEE_SPACE_D, "$1/D$2");
    cleaned = replace_first(cleaned, &IEEE_IEEE_STAGE, "$1/$2");
    cleaned = replace_first(cleaned, &ISO_SPACE_IEEE, "ISO/IEC/IEEE");
    cleaned = replace_first(cleaned, &ISO_SPACE_IEC, "ISO/IEC");
    cleaned = replace_first(cleaned, &IS0, "ISO/");
    cleaned = replace_first(cleaned, &IEEE_DASH_P, "ISO/IEC/IEEE P$1-$2/DIS, $3");
    cleaned = replace_first(cleaned, &CSA_DRAFT_NUM, "IEEE/CSA $1/D$3");
    cleaned = replace_first(cleaned, &APPROVED_DRAFT_P, "IEEE Approved Draft Std $1");
    cleaned = replace_first(cleaned, &APPROVED_DRAFT_SLASH, "$1/D");
    cleaned = replace_first(cleaned, &AIEE_NO_DOT, "AIEE No. $1");
    cleaned = replace_first(cleaned, &AIEE_NO_LOWER, "AIEE No ");
    cleaned = replace_first(cleaned, &AIEE_STD_NO, "AIEE Standard No ");
    cleaned = replace_first(cleaned, &IEEE_PSI, "IEEE/ASTM PSI $1");
    cleaned = replace_first(cleaned, &IEEE_IEEE_PC_UNDERSCORE, "$1/D");
    cleaned = replace_first(cleaned, &IEC_P_IEEE_PC, "IEC/IEEE $2/D");
    cleaned = replace_first(cleaned, &IEC_IEC_P, "IEC/IEEE $1");
    cleaned = replace_first(cleaned, &NACE_IEEE, "$1 ($2)");
    cleaned = replace_literal(cleaned, "Edn.", "Edition");
    cleaned = replace_literal(cleaned, "ASHARE", "ASHRAE");
    cleaned = replace_first(cleaned, &LEADING_PC, "P$1");
    // A two-digit draft designator spelled without its D.
    cleaned = replace_first(cleaned, &TWO_DIGIT_DRAFT, "IEEE $1/D$2, $3 $4");
    cleaned = replace_first(cleaned, &DRAFT_GLUED_MONTH, "$1, $2");
    cleaned = replace_first(cleaned, &ANSI_IEEE_STD_COLON, "$1");
    cleaned = replace_first(cleaned, &IEEE_IEC_EDITION, "$1; $2");
    cleaned = replace_first(cleaned, &IEEE_NO_ASA, "IEEE Std $1 (ASA $2)");
    cleaned
}

/// The bare-IEEE Std insertion, with its two negative lookaheads spelled
/// out: the `IEEE <digit>` head gains `Std` unless it already prints
/// `Std`, or prints the ISO-style colon-year form.
fn ieee_std_insertion(cleaned: String) -> String {
    static COLON_YEAR: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"^[\dA-Za-z.-]+:\d{4}\b"));
    let Some(rest) = cleaned.strip_prefix("IEEE ") else {
        return cleaned;
    };
    // `(?!Std\b)`
    if let Some(after) = rest.strip_prefix("Std") {
        let std_word_boundary = after
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        if std_word_boundary {
            return cleaned;
        }
    }
    // `(?![\dA-Za-z.-]+:\d{4}\b)`
    if COLON_YEAR.is_match(rest) {
        return cleaned;
    }
    if !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return cleaned;
    }
    format!("IEEE Std {rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_the_aiee_and_copublished_routes() {
        let aiee = pre_parse("AIEE No 1-1962");
        assert_eq!(aiee.dispatch, Dispatch::AieeSimple);
        let copublished = pre_parse("IEC/IEEE 60076-16 Edition 2.0 2018-09");
        assert_eq!(copublished.dispatch, Dispatch::IecIeeeCopublished);
        let standard = pre_parse("IEEE Std 802.3-2022");
        assert_eq!(standard.dispatch, Dispatch::Standard);
    }

    #[test]
    fn inserts_the_std_word_on_a_bare_ieee_head() {
        assert_eq!(preprocess_ieee("IEEE 802.3-2022"), "IEEE Std 802.3-2022");
        assert_eq!(
            preprocess_ieee("IEEE Std 802.3-2022"),
            "IEEE Std 802.3-2022"
        );
        assert_eq!(
            preprocess_ieee("IEEE 8802-1AE:2013/Amd.1-2015"),
            "IEEE 8802-1AE:2013/Amd.1-2015"
        );
    }
}
