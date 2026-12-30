//! The NIST pre-parser normalization: every regex stage the reference
//! applies before the grammar sees the string.
//!
//! Port of the gem's `lib/pubid/nist/preprocessor.rb` +
//! `data/nist/update_codes.yaml` (the update-codes table is applied first,
//! in file order: a plain key is a full-line literal, a `/…/` key is a
//! `gsub`). pubid-ts `flavors/nist/preprocessor.ts` is the mirror.
//!
//! Stage order is load-bearing — later stages match patterns produced by
//! earlier ones, so reordering needs the whole corpus gate.
//!
//! `regex` carries no lookaround, so every reference pattern that used one
//! is expressed here as the same pattern minus the assertion plus an
//! explicit [`guard`] on the text before and after the match
//! ([`gsub_guarded`]).

use std::sync::LazyLock;

use regex::{Captures, Match, Regex};

use super::re;

/// The outcome of preprocessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preprocessed {
    /// The normalized string the grammar reads.
    pub cleaned: String,
    /// Whether the input used the dot-separated machine-readable form.
    pub mr: bool,
}

/// One update-codes entry: a literal full-line key, a `gsub` pattern, or
/// one of the two entries whose reference pattern carries a lookaround.
enum UpdateCode {
    /// A plain key, anchored to the full line.
    Line(&'static str, &'static str),
    /// A regex key with its replacement.
    Pattern(&'static str, &'static str),
    /// `/,\s+(Rev\.|Part\.|Vol\.|Revision|Volume|Part)(?=\s|\d)/` → ` \1`.
    CommaBeforeLongPrefix,
    /// `/NBS CRPL-F-B(?=\d+)/` → `NBS CRPL-F-B `.
    CrplBandSpace,
    /// `/(?<=\d)(pt)(?!\d)/` → `(por)` — a digit-led `pt` that is not
    /// followed by another digit (so `1-2pt3` stays a part).
    PtAfterDigit,
}

/// `data/nist/update_codes.yaml`, in file order (the order is the file's,
/// because the entries feed on each other).
const UPDATE_CODES: &[UpdateCode] = &[
    UpdateCode::Line("NBS MN", "NBS MONO"),
    UpdateCode::Line("NIST MN", "NIST MONO"),
    UpdateCode::Pattern(r"\bMonograph\b", "MONO"),
    UpdateCode::CommaBeforeLongPrefix,
    UpdateCode::Line("NIST MP", "NBS MP"),
    UpdateCode::Line("NIST SP 260-162 2006ed.", "NIST SP 260-162e2006"),
    UpdateCode::Line("NIST AI NIST AI 100-2e2023 ipd", "NIST AI 100-2e2023 ipd"),
    UpdateCode::Line("NBS CIRC 154suprev", "NBS CIRC 154r1sup"),
    UpdateCode::Line("NBS CIRC supJun1925-Jun1926", "NBS CIRC 24e7sup2"),
    UpdateCode::Line("NBS CIRC supJun1925-Jun1927", "NBS CIRC 24e7sup3"),
    UpdateCode::Line("NBS.CIRC.supJun1925-Jun1926", "NBS CIRC 24e7sup2"),
    UpdateCode::Line("NBS.CIRC.supJun1925-Jun1927", "NBS CIRC 24e7sup3"),
    UpdateCode::Pattern(r"^NBS CIRC sup$", "NBS CIRC 24e7sup"),
    UpdateCode::Line("NBS CIRC 25sup-1924", "NBS CIRC 25sup"),
    UpdateCode::Line("NIST SP 260-126 rev 2013", "NIST SP 260-126r2013"),
    UpdateCode::Line("NIST CSRC White Paper", "NIST CSWP"),
    UpdateCode::Line("NIST SP 800-56ar", "NIST SP 800-56Ar1"),
    UpdateCode::Line("NIST.LCIRC", "NIST.LC"),
    UpdateCode::Line("NBS.LCIRC", "NBS.LC"),
    UpdateCode::Line("NIST LCIRC", "NIST LC"),
    UpdateCode::Line("NBS LCIRC", "NBS LC"),
    UpdateCode::Line("NIST SP 800-57Pt3r1", "NIST SP 800-57pt3r1"),
    UpdateCode::Line("NISTIR", "NIST IR"),
    UpdateCode::Line("NIST FIPS", "FIPS"),
    UpdateCode::Line("NIST.CSWP.01162020pt", "NIST.CSWP.01162020(por)"),
    UpdateCode::Pattern(r"^NBS FIPS 11-1-Sep30$", r"NBS FIPS 11-1-Sep30/1977"),
    UpdateCode::Pattern(r"^NBS FIPS 89-Sep1$", r"NBS FIPS 89-Sep1981"),
    UpdateCode::Pattern(r"^FIPS PUB 54-1-Jan15$", "FIPS 54-1"),
    UpdateCode::Pattern(r"^FIPS 54-1-Jan15$", "FIPS 54-1"),
    UpdateCode::Pattern(r"^FIPS 54-1-Jan17$", "FIPS 54-1-Jan17/1991"),
    UpdateCode::Line("FIPS PUB", "FIPS"),
    UpdateCode::Line("NBS CRPL c4-4", "NBS CRPL 4-4"),
    UpdateCode::Line(
        "NIST AMS 300-8r1 (February 2021 update)",
        "NIST AMS 300-8r1/Upd1-202102",
    ),
    UpdateCode::Line("NIST AMS 300-8r1/upd", "NIST AMS 300-8r1/Upd1-202102"),
    UpdateCode::Line("NIST IR 8115r1-upd", "NIST IR 8115r1/Upd1-202103"),
    UpdateCode::Line("NIST IR 8170-upd", "NIST IR 8170/Upd1-202003"),
    UpdateCode::Line("NIST TN 2150-upd", "NIST TN 2150/Upd1-202102"),
    UpdateCode::Line("NIST.TN.2150-upd", "NIST.TN.2150-upd1-202102"),
    UpdateCode::Line("NBS IR 73-197r", "NBS IR 73-197r1"),
    UpdateCode::Line("NBS.HB.105-1r1990", "NIST.HB.105-1r1990"),
    UpdateCode::Line("NBS.HB.28p11969", "NBS.HB.28-1969pt1"),
    UpdateCode::Line("NIST HB 105-1-1990", "NIST HB 105-1r1990"),
    UpdateCode::Line("NBS.FIPS.100-1-1991", "NIST.FIPS.100-1-1991"),
    UpdateCode::Line("NBS.LC.1088sp", "NBS.LC.1088.spa"),
    UpdateCode::Line("NBS LC 1088sp", "NBS LC 1088 spa"),
    UpdateCode::Line("NIST SP 955 Suppl.", "NIST SP 955sup"),
    UpdateCode::Line("NIST SP 800-38e", "NIST SP 800-38E"),
    UpdateCode::Line("NIST SP 782-1995-96", "NIST SP 782-1995"),
    UpdateCode::Line("NIST FIPS 54-Jan15", "NIST FIPS 54"),
    UpdateCode::Line("NBS report ;", "NBS RPT"),
    UpdateCode::Line("NBS TN 467p1adde1", "NBS TN 467pt1-add"),
    UpdateCode::Line("NIST SP 1011-II-1.0", "NIST SP 1011v2ver1.0"),
    UpdateCode::Line("NIST SP 1011-II-1 0", "NIST SP 1011v2ver1.0"),
    UpdateCode::Line("NIST SP 1011-I-2.0", "NIST SP 1011v1ver2.0"),
    UpdateCode::Line("NIST SP 1011-I-2 0", "NIST SP 1011v1ver2.0"),
    UpdateCode::Line("NIST SP 500-281-v1.0", "NIST SP 500-281v1.0"),
    UpdateCode::Line("NIST IR 8259Aes", "NIST IR 8259A(spa)"),
    UpdateCode::Line("NIST IR 8259Apt", "NIST IR 8259A(por)"),
    UpdateCode::Line("NIST IR 8211-upd", "NIST IR 8211/Upd1-2021"),
    UpdateCode::Line("NIST IR 8115r1/upd", "NIST IR 8115r1/Upd1-2021"),
    UpdateCode::Line("NBS CS v", "NBS CSM v"),
    UpdateCode::Line("NIST SP 800-57p1r2006", "NIST SP 800-57pt1r1"),
    UpdateCode::Line("NIST SP 800-57p1r2007", "NIST SP 800-57pt1r2"),
    UpdateCode::Line("NIST SP 500-268v1 1", "NIST SP 500-268v1.1"),
    UpdateCode::Line("NIST SP 500-270v1 1", "NIST SP 500-270v1.1"),
    UpdateCode::Line("NIST SP 500-280v2 1", "NIST SP 500-280v2.1"),
    UpdateCode::Line("NIST SP 500-281-v1 0", "NIST SP 500-281v1.0"),
    UpdateCode::Line("NIST SP 800-63v1 0 1", "NIST SP 800-63v1.0.1"),
    UpdateCode::Line("NIST SP 800-63v1 0 2", "NIST SP 800-63v1.0.2"),
    UpdateCode::Line("NIST SP 955 Suppl", "NIST SP 955sup"),
    UpdateCode::Line("NIST SP 984 4", "NIST SP 984-4"),
    UpdateCode::Line("NISTPUB 0413171251", "NIST TN 1648-2009"),
    UpdateCode::Pattern(r"\-draft$", " (Draft)"),
    UpdateCode::Pattern(r"\-draft2$", " 2pd"),
    UpdateCode::Line("NIST HB 135e2022-upd1", "NIST HB 135e2022/Upd1-202205"),
    UpdateCode::Line("NIST SP 1900-206-upd1", "NIST SP 1900-206/Upd1-202202"),
    UpdateCode::Line("NIST TN 2207-upd1", "NIST TN 2207/Upd1-202205"),
    UpdateCode::Line("NIST IR 8290-upd1", "NIST IR 8290/Upd1-202205"),
    UpdateCode::Line("NIST IR 8413-upd1", "NIST IR 8413/Upd1-202207"),
    UpdateCode::Line("NIST IR 85-3273-37-upd1", "NIST IR 85-3273-37/Upd1-202205"),
    // `/NBS CRPL-F-B(?=\d+)/` — the space only when a digit follows.
    UpdateCode::CrplBandSpace,
    UpdateCode::Line("NIST.AMS.300-8r1/upd", "NIST.AMS.300-8r1-upd1"),
    UpdateCode::Line("NIST.hb.150-1-2017", "NIST.HB.105-1r2017"),
    UpdateCode::Line("nbs.tn.671", "NBS.TN.671"),
    UpdateCode::Line("NIST.TN.1648_2009", "NIST.TN.1648e2009"),
    UpdateCode::Line("NBS NSRDS", "NSRDS-NBS"),
    UpdateCode::Line("nist ir", "NIST IR"),
    UpdateCode::Pattern(r"(?<pre>\d)es", "${pre}(spa)"),
    UpdateCode::Pattern(r"(?<pre>\d)chi", "${pre}(zho)"),
    UpdateCode::Pattern(r"(?<pre>\d)viet", "${pre}(vie)"),
    UpdateCode::Pattern(r"(?<pre>\d)port", "${pre}(por)"),
    UpdateCode::PtAfterDigit,
    UpdateCode::Pattern(r"(?<pre>\d)id", "${pre}(ind)"),
];

/// The update-codes table applied to a raw input (`Core::UpdateCodes.apply`).
fn apply_update_codes(input: &str) -> String {
    static COMMA_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
        crate::regex_cache::cached_regex(r",\s+(Rev\.|Part\.|Vol\.|Revision|Volume|Part)")
    });
    static CRPL_BAND: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"NBS CRPL-F-B"));
    static PT_AFTER_DIGIT: LazyLock<Regex> =
        LazyLock::new(|| crate::regex_cache::cached_regex(r"(\d)pt"));

    let mut code = input.to_string();
    for entry in UPDATE_CODES {
        code = match entry {
            UpdateCode::Line(from, to) => {
                if code == *from {
                    (*to).to_string()
                } else {
                    code
                }
            }
            // `(?=\s|\d)` — only before whitespace or a digit.
            UpdateCode::CommaBeforeLongPrefix => gsub_guarded(
                code,
                &COMMA_PREFIX,
                |captures| format!(" {}", &captures[1]),
                |text, matched| {
                    text[matched.end()..]
                        .chars()
                        .next()
                        .is_some_and(|next| next.is_whitespace() || next.is_ascii_digit())
                },
            ),
            // `(?=\d+)` — only before a digit.
            UpdateCode::CrplBandSpace => gsub_guarded(
                code,
                &CRPL_BAND,
                |_| "NBS CRPL-F-B ".to_string(),
                |text, matched| {
                    text[matched.end()..]
                        .chars()
                        .next()
                        .is_some_and(|next| next.is_ascii_digit())
                },
            ),
            // `(?<=\d)(pt)(?!\d)` — the digit is kept, and a trailing
            // digit keeps the part notation.
            UpdateCode::PtAfterDigit => gsub_guarded(
                code,
                &PT_AFTER_DIGIT,
                |captures| format!("{}(por)", &captures[1]),
                |text, matched| {
                    text[matched.end()..]
                        .chars()
                        .next()
                        .is_none_or(|next| !next.is_ascii_digit())
                },
            ),
            UpdateCode::Pattern(pattern, replacement) => {
                let regex = re(pattern);
                gsub(code, regex, replacement)
            }
        };
    }
    code
}

/// Expand a `$1`/`${name}` replacement against the captures.
fn expand(replacement: &str, captures: &Captures) -> String {
    let mut out = String::new();
    let mut rest = replacement;
    while let Some(position) = rest.find('$') {
        out.push_str(&rest[..position]);
        rest = &rest[position + 1..];
        if let Some(braced) = rest.strip_prefix('{') {
            let end = braced.find('}').expect("unclosed ${name}");
            let name = &braced[..end];
            let resolved = if name.chars().all(|c| c.is_ascii_digit()) {
                captures.get(name.parse::<usize>().expect("capture index"))
            } else {
                captures.name(name)
            };
            out.push_str(resolved.map(|m| m.as_str()).unwrap_or(""));
            rest = &braced[end + 1..];
        } else {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                out.push('$');
            } else {
                out.push_str(
                    captures
                        .get(digits.parse::<usize>().expect("capture index"))
                        .map(|m| m.as_str())
                        .unwrap_or(""),
                );
                rest = &rest[digits.len()..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A `gsub` whose matches must also satisfy `guard`, which sees the whole
/// input and the match (the reference's lookarounds).
///
/// The input is threaded by value: a stage whose pattern does not match
/// hands the string back untouched instead of allocating a copy. The
/// preprocessor runs ~140 stages per row, so the unconditional copy was
/// the per-parse allocation floor of the nist lane.
fn gsub_guarded(
    input: String,
    pattern: &Regex,
    replacement: impl Fn(&Captures) -> String,
    guard: impl Fn(&str, &Match) -> bool,
) -> String {
    if !pattern.is_match(&input) {
        return input;
    }
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0usize;
    for captures in pattern.captures_iter(&input) {
        let matched = captures.get(0).expect("group 0");
        if !guard(&input, &matched) {
            continue;
        }
        out.push_str(&input[cursor..matched.start()]);
        out.push_str(&replacement(&captures));
        cursor = matched.end();
    }
    out.push_str(&input[cursor..]);
    out
}

/// A plain `gsub` (no assertion).
fn gsub(input: String, pattern: &Regex, replacement: &str) -> String {
    gsub_guarded(
        input,
        pattern,
        |captures| expand(replacement, captures),
        |_, _| true,
    )
}

/// A `gsub` with a callback (no assertion).
fn gsub_cb(input: String, pattern: &Regex, replacement: impl Fn(&Captures) -> String) -> String {
    gsub_guarded(input, pattern, replacement, |_, _| true)
}

/// `String#sub`: the first occurrence only.
fn sub_cb(input: String, pattern: &Regex, replacement: impl Fn(&Captures) -> String) -> String {
    if !pattern.is_match(&input) {
        return input;
    }
    match pattern.captures(&input) {
        Some(captures) => {
            let matched = captures.get(0).expect("group 0");
            let mut out = String::with_capacity(input.len());
            out.push_str(&input[..matched.start()]);
            out.push_str(&replacement(&captures));
            out.push_str(&input[matched.end()..]);
            out
        }
        None => input,
    }
}

// ---------------------------------------------------------------------------
// The stage patterns
// ---------------------------------------------------------------------------

macro_rules! stage_regexes {
    ($( $name:ident => $pattern:literal ),* $(,)?) => {
        $(
            static $name: LazyLock<Regex> =
                LazyLock::new(|| crate::regex_cache::cached_regex($pattern));
        )*
    };
}

stage_regexes!(
    SPURIOUS_U => r"(\d)U([a-z])",
    NBS_HEAD => r"(?i)^nbs\b",
    NIST_HEAD => r"(?i)^nist\b",
    PUBLISHER_SERIES_GLUED => r"(?i)^(NBS|NIST)(IR|FIPS|GCR|HB|MONO|MP|NCSTAR|NSRDS)",
    LOWERCASE_SERIES_WORD => r"(?i)\b(ir|sp|tn|hb|fips|ams|vts)\b",
    LONE_LC => r"\bLC\b",
    LCIRC_SUPPLEMENT_HEAD => r"\bNBS LCIRC\b",
    LCIRC_MR_SLASH_YEAR => r"\bNBS\.LCIRC\.(\d+r\d+/\d{4})",
    LCIRC_MR_REVISION => r"\bNBS\.LCIRC\.(\d+r\d+)\b",
    ROMAN_REVISION_SPACING => r"([-\d]+[IVX]+[-\d]+)\s+(\d+)",
    REV_YEAR => r"(\d)(rev\d{4})",
    DOTTED_EDITION_DATE => r"(\d+e\d+)\.([A-Za-z]{3,9}\d{4})",
    IR_SLASH_YEAR => r"(\d)r(\d{1,2})/(\d{2,4})",
    SLASH_YEAR => r"(\d)(r\d+/\d{4})",
    BARE_YEAR_REVISION => r"\b(r\d{4})\b",
    MONTH_YEAR_REVISION => r"(\d)(r[A-Z][a-z]{2,8}\d{4})",
    DASH_TRAILING_LETTER => r"(\d)-([a-z])$",
    DASH_LETTER_TAIL => r"(\d)-([a-z])",
    TRAILING_LETTER => r"(\d)([a-qs-z])$",
    TRAILING_LETTER_TAIL => r"(\d)([a-qs-z])",
    REVISION_LETTER => r"(\d)(r)(\d+)([a-z])$",
    LETTER_BEFORE_REVISION => r"(\d)([a-z])(r\d)",
    LETTER_BEFORE_VOLUME => r"(\d)([a-qs-z])(v\d+)",
    DATED_VOLUME => r"(\d{2}-\d{4})\s+(\d)$",
    DASHED_DRAFT => r"(\d)-draft(\d)",
    GLUED_DRAFT => r"(\d)draft(\d)",
    SUPREV_TYPO => r"(\d)suprev",
    LETTER_REVISION_DRAFT => r"(\d{2,})([A-Z])(r\d+)([-\s]draft\d*)",
    ROMAN_VOLUME => r"(\d+)-([IVX]+)-(\d+(?:\.\d+)*)",
    SUPP_SLASH_YEAR => r"(\d)(supp\d+/\d{4})",
    PT_REVISION => r"(\d)Pt(\d+)(r\d+)",
    GLUED_VER => r"(\d)ver(\d)",
    VER_EDITION => r"ver(\d+)e(\d{4})",
    VER_VOLUME => r"ver(\d+)v(\d+)",
    DOTTED_VOLUME => r"(\d)(v\d+\.\d+)",
    VOLUME_MINOR => r"(\d)(v\d+)\s+(\d+)$",
    VOLUME_MINOR_MINOR => r"(\d)(v\d+)\s+(\d+)\s+(\d+)$",
    VOLUME_LETTER_DASH => r"(\d)(v\d+[a-z]-[a-z])",
    VOLUME_UPPER => r"(\d)(v\d+[A-Z])",
    VOLUME_CASE => r"(v\d+)([A-Z])-([A-Z])",
    EDITION_YEAR_DOTTED => r"(\d{4})ed\.(\d+)",
    EDITION_YEAR => r"(\d{4})ed\.",
    GLUED_DOTTED_EDITION => r"(\d)e(\d+\.\d{1,2})",
    REVISION_WITH_LETTER => r"(\d+)(r\d{1,2})([a-z])",
    REVISION_BEFORE_MARKER => r"(\d+)(r\d{1,2})",
    VERSION_DOTTED_PAIR => r"(\b(?:v|\d)[v\d]*[-A-Z]*)\s+(\d+)\s+(\d+)",
    VERSION_DOTTED_SINGLE => r"(\b(?:v|\d)[v\d]*)\s+(\d+)",
    DASH_UPDATE => r"(\d+)-upd(\d*)",
    SLASH_UPDATE => r"(\d+)/upd(\d*)",
    LOWER_DASH_UPDATE => r"([a-z]\d+)-upd",
    LOWER_SLASH_UPDATE => r"([a-z]\d+)/upd",
    UPPER_DASH_UPDATE => r"(\d+[A-Z])-upd(\d*)",
    UPPER_SLASH_UPDATE => r"(\d+[A-Z])/upd(\d*)",
    SUP_DIGIT => r"(\d)(sup\d)",
    SUP_P_PLUS => r"(\d)(su[p]+)(\d)",
    SUP_LITERAL_PLUS => r"(\d)(sup\+)(\d)",
    SUP_DIGITS => r"(\d)(sup\d+)",
    UPPER_SUP => r"(\d+[A-Z])sup\b",
    SUP_SLASH_YEAR => r"(\d+)sup(\d+/\d{4})",
    SUPP_DASH_YEAR => r"(\d)(supp?)-(\d{4})",
    LETTER_REVISION_BARE => r"(\d[a-z])r\b",
    TRAILING_R => r"(\d)r$",
    REVISION_LANGUAGE => r"(r\d+)(es|pt|chi|viet|port|esp)\b",
    MR_TRANSLATION => r"^([A-Z]+\.[A-Z]+\.\d+)\.([a-z]{2,4})$",
    SPACED_TRANSLATION_TAIL => r"^([A-Z]+[. ][A-Z]+[. ]\d+[A-Z]?)\.(ara|fra|fre|ind|jpn|kor|por|slo|spa|ukr|vie|zho|es|sp|pt|id|chi|viet|port|esp)$",
    DASH_YEAR => r"(\d(?:[A-DF-Za-df-z]?))-(\d{4})",
    DOT_DOT => r"\.\.",
    TRAILING_ADD_DOT => r"\.Add\.$",
    MR_GLUED_EDITION => r"([A-Z])e(\d)",
    TRAILING_UPD => r"-upd$",
    CIRC_SUPPLEMENT_RANGE => r"(CIRC[ .])(supp?)(\d{4})e(\d{4})",
    HANDBOOK_EDITION => r"\b(HB\s*)(\d[\d-]*)e(\d{4})",
    OWMWP_DATE => r"\b(OWMWP|OWMWP\s*)[^:\s]*?(\d{2})-(\d{2})e(\d{4})",
    REPORT_YEAR_RANGE => r"\b(RPT|RPT\s*)([^:\s]*?)(\d{4})e(\d{4})",
    DASH_VERBOSE_VERSION => r"-v(\d+\.\d+)",
    VERBOSE_VERSION => r"\bVer\.\s+(\d+(?:\.\d+)*)",
    BARE_VERSION => r"\bv(\d+\.\d+(?:\.\d+)*)",
    UPPER_P_PART => r"(\d)P(\d)",
    LONE_PART_LETTER => r"\b([pn])(\d+)",
    GLUED_PART => r"(\d)([pP]\d+)",
    CRPL_BAND_SPACE => r"(NBS CRPL-F-[AB])(\d)",
    CRPL_BAND_SPACE_BARE => r"(CRPL-F-[AB])(\d)",
    COMPOUND_VOLUME => r"(\d+-\d+)(v\d+)",
    SUPPL_KEYWORD => r"(\d+)\s+Suppl\b",
    VERSION_KEYWORD => r"\s+Version\s+(\d+)",
    REVISION_KEYWORD => r"\s+Revision\s+\(r\)",
    PART_KEYWORD => r"\s+Part\s+(\d+)",
    ADD_KEYWORD => r"(?i)(\d[a-z]?)\s+Add\b\.?",
    REV_KEYWORD => r"(\d+)\s+rev\s+(\d{4})",
    REPORT_SEMICOLON => r"\breport\s*;\s*",
    REPORT_WORD => r"\breport\b",
);

/// `Preprocessor#call`: every normalization stage, in the validated order.
pub fn preprocess(input: &str) -> Preprocessed {
    let mut cleaned = apply_update_codes(input.trim());
    // The format describes the string the parser will see: frozen right
    // after the update-codes remap, before the stages' cosmetic spacing.
    let mr = cleaned.contains('.') && !cleaned.contains(char::is_whitespace);

    if !mr {
        // Short-form "supprev" is the catalogue spelling of the plain
        // supplement; the revision-bearing identity is the mr spelling.
        cleaned = cleaned.replace("supprev", "sup");
    }

    // normalize_spurious_u_suffix!
    cleaned = gsub(cleaned, &SPURIOUS_U, "$1$2");

    // normalize_publisher_and_series!
    cleaned = sub_cb(cleaned, &NBS_HEAD, |_| "NBS".to_string());
    cleaned = sub_cb(cleaned, &NIST_HEAD, |_| "NIST".to_string());
    cleaned = gsub(cleaned, &PUBLISHER_SERIES_GLUED, "$1 $2");
    cleaned = sub_cb(cleaned, &LOWERCASE_SERIES_WORD, |captures| {
        captures[0].to_uppercase()
    });
    // `\bLC\b(?!IRC)` — the lone `LC` only when `IRC` does not follow.
    cleaned = gsub_guarded(
        cleaned,
        &LONE_LC,
        |_| "LCIRC".to_string(),
        |text, matched| !text[matched.end()..].starts_with("IRC"),
    );

    // normalize_fips_pub_alias!
    cleaned = sub_cb(cleaned, re(r"(?i)^(?:NIST )?FIPS PUB\b"), |_| {
        "NIST FIPS".to_string()
    });

    // normalize_lcirc_supplement_contexts!
    cleaned = gsub_guarded(
        cleaned,
        &LCIRC_SUPPLEMENT_HEAD,
        |_| "NBS.LCIRC".to_string(),
        |text, matched| {
            let tail = &text[matched.end()..];
            re(r"\b(?:supp?|sup\+|r\d+/)\d").is_match(tail)
        },
    );
    cleaned = gsub(cleaned, &LCIRC_MR_SLASH_YEAR, "NBS LCIRC $1");
    cleaned = gsub(cleaned, &LCIRC_MR_REVISION, "NBS LCIRC $1");

    // normalize_revision_spacing!
    cleaned = gsub(cleaned, &ROMAN_REVISION_SPACING, "$1.$2");
    cleaned = gsub_guarded(
        cleaned,
        &REV_YEAR,
        |captures| format!("{} {}", &captures[1], &captures[2]),
        // `(?<!e)` — the digit the revision follows is not an edition's `e`.
        |text, matched| matched.start() == 0 || text.as_bytes()[matched.start() - 1] != b'e',
    );
    cleaned = gsub(cleaned, &DOTTED_EDITION_DATE, "${1}rev$2");
    // normalize_ir_slash_year_to_update!
    if re(r"\bIR\b").is_match(&cleaned) && !cleaned.contains("CIRC") {
        cleaned = gsub_cb(cleaned, &IR_SLASH_YEAR, |captures| {
            let year = &captures[3];
            let yyyy = if year.len() == 2 {
                format!("19{year}")
            } else {
                year.to_string()
            };
            let month: u32 = captures[2].parse().unwrap_or(0);
            format!("{}/Upd1-{yyyy}{month:02}", &captures[1])
        });
    }
    if !cleaned.contains("LCIRC") && !cleaned.contains("CIRC") {
        cleaned = gsub(cleaned, &SLASH_YEAR, "$1 $2");
    }
    cleaned = gsub(cleaned, &BARE_YEAR_REVISION, " $1");
    cleaned = gsub(cleaned, &MONTH_YEAR_REVISION, "$1 $2");

    // normalize_letter_suffix_casing!
    cleaned = gsub_cb(cleaned, &DASH_TRAILING_LETTER, |captures| {
        format!("{}-{}", &captures[1], captures[2].to_uppercase())
    });
    cleaned = gsub_guarded(
        cleaned,
        &DASH_LETTER_TAIL,
        |captures| format!("{}-{}", &captures[1], captures[2].to_uppercase()),
        |text, matched| {
            text[matched.end()..]
                .chars()
                .next()
                .is_some_and(|next| next == '-' || next == '.' || next.is_whitespace())
        },
    );
    cleaned = gsub_cb(cleaned, &TRAILING_LETTER, |captures| {
        format!("{}{}", &captures[1], captures[2].to_uppercase())
    });
    cleaned = gsub_guarded(
        cleaned,
        &TRAILING_LETTER_TAIL,
        |captures| format!("{}{}", &captures[1], captures[2].to_uppercase()),
        |text, matched| re(r"^\s*[-.\s]\s*[aA]dd").is_match(&text[matched.end()..]),
    );
    cleaned = gsub_cb(cleaned, &REVISION_LETTER, |captures| {
        format!(
            "{}{}{}{}",
            &captures[1],
            &captures[2],
            &captures[3],
            captures[4].to_uppercase()
        )
    });
    cleaned = gsub_cb(cleaned, &LETTER_BEFORE_REVISION, |captures| {
        format!(
            "{}{}{}",
            &captures[1],
            captures[2].to_uppercase(),
            &captures[3]
        )
    });
    if !cleaned.contains("NCSTAR") {
        cleaned = gsub_cb(cleaned, &LETTER_BEFORE_VOLUME, |captures| {
            format!(
                "{}{}{}",
                &captures[1],
                captures[2].to_uppercase(),
                &captures[3]
            )
        });
    }

    // normalize_draft_and_volume!
    cleaned = gsub(cleaned, &DATED_VOLUME, "$1 v$2");
    cleaned = gsub(cleaned, &DASHED_DRAFT, "$1 -draft $2");
    cleaned = gsub(cleaned, &GLUED_DRAFT, "$1 -draft $2");
    cleaned = gsub(cleaned, &SUPREV_TYPO, "${1}supprev");
    cleaned = gsub(cleaned, &LETTER_REVISION_DRAFT, "$1$2 $3$4");

    // convert_roman_volumes!
    cleaned = gsub_cb(cleaned, &ROMAN_VOLUME, |captures| {
        format!(
            "{} v{} ver{}",
            &captures[1],
            roman_to_arabic(&captures[2]),
            &captures[3]
        )
    });

    // normalize_supplement_and_part!
    cleaned = gsub(cleaned, &SUPP_SLASH_YEAR, "$1 $2");
    cleaned = gsub(cleaned, &PT_REVISION, "$1 pt$2 $3");

    // normalize_version_notation!
    cleaned = gsub(cleaned, &GLUED_VER, "$1 ver $2");
    cleaned = gsub(cleaned, &VER_EDITION, "ver$1 e$2");
    cleaned = gsub(cleaned, &VER_VOLUME, "ver$1 v$2");
    cleaned = gsub(cleaned, &DOTTED_VOLUME, "$1 $2");
    cleaned = gsub(cleaned, &DOTTED_VOLUME, "$1 $2");
    cleaned = gsub(cleaned, &VOLUME_MINOR, "$1 $2.$3");
    cleaned = gsub(cleaned, &VOLUME_MINOR_MINOR, "$1 $2.$3.$4");
    cleaned = gsub(cleaned, &VOLUME_LETTER_DASH, "$1 $2");
    cleaned = gsub(cleaned, &VOLUME_UPPER, "$1 $2");
    cleaned = gsub_cb(cleaned, &VOLUME_CASE, |captures| {
        format!(
            "{}{}-{}",
            &captures[1],
            &captures[2],
            captures[3].to_lowercase()
        )
    });

    // normalize_edition_year_suffix!
    cleaned = gsub(cleaned, &EDITION_YEAR_DOTTED, "e$1.$2");
    cleaned = gsub(cleaned, &EDITION_YEAR, "e$1");

    // normalize_glued_dotted_edition!
    cleaned = gsub_guarded(
        cleaned,
        &GLUED_DOTTED_EDITION,
        |captures| format!("{} e{}", &captures[1], &captures[2]),
        |text, matched| {
            text[matched.end()..]
                .chars()
                .next()
                .is_none_or(|next| !next.is_ascii_digit())
        },
    );

    // normalize_revision_with_letter!
    cleaned = gsub_guarded(
        cleaned,
        &REVISION_WITH_LETTER,
        |captures| {
            format!(
                "{}{}{}",
                &captures[1],
                &captures[2],
                captures[3].to_uppercase()
            )
        },
        |text, matched| {
            text[matched.end()..]
                .chars()
                .next()
                .is_some_and(|next| next == '-' || next.is_ascii_uppercase())
        },
    );
    cleaned = gsub_guarded(
        cleaned,
        &REVISION_BEFORE_MARKER,
        |captures| format!("{} {}", &captures[1], &captures[2]),
        |text, matched| {
            // `(?![a-zA-Z])(?=[A-Z]|-(?=[A-Z])|\/(?:upd|errata|insert))`: the
            // second lookahead's bare `[A-Z]` is unreachable under the
            // first (a letter cannot follow), so a dash-before-capital or a
            // slash-marker is what survives.
            let tail = &text[matched.end()..];
            let mut chars = tail.chars();
            match chars.next() {
                Some('-') => chars.next().is_some_and(|c| c.is_ascii_uppercase()),
                Some('/') => ["upd", "errata", "insert"]
                    .iter()
                    .any(|marker| tail[1..].starts_with(marker)),
                _ => false,
            }
        },
    );

    // normalize_version_dotted_spaces!
    cleaned = gsub_guarded(
        cleaned,
        &VERSION_DOTTED_PAIR,
        |captures| format!("{}.{}.{}", &captures[1], &captures[2], &captures[3]),
        |text, matched| !draft_stage_follows(&text[matched.end()..]),
    );
    cleaned = gsub_guarded(
        cleaned,
        &VERSION_DOTTED_SINGLE,
        |captures| format!("{}.{}", &captures[1], &captures[2]),
        |text, matched| !draft_stage_follows(&text[matched.end()..]),
    );

    // normalize_update_markers!
    cleaned = gsub(cleaned, &DASH_UPDATE, "$1 -upd$2");
    cleaned = gsub(cleaned, &SLASH_UPDATE, "$1 /upd$2");
    cleaned = gsub(cleaned, &LOWER_DASH_UPDATE, "$1 -upd");
    cleaned = gsub(cleaned, &LOWER_SLASH_UPDATE, "$1 /upd");
    cleaned = gsub(cleaned, &UPPER_DASH_UPDATE, "$1 -upd$2");
    cleaned = gsub(cleaned, &UPPER_SLASH_UPDATE, "$1 /upd$2");

    // normalize_supplement_variants!
    cleaned = gsub(cleaned, &SUP_DIGIT, "$1 $2");
    cleaned = gsub(cleaned, &SUP_P_PLUS, "$1 $2$3");
    cleaned = gsub(cleaned, &SUP_LITERAL_PLUS, "$1 $2$3");
    cleaned = gsub(cleaned, &SUP_DIGITS, "$1 $2");
    cleaned = gsub(cleaned, &SUP_DIGITS, "$1 $2");
    cleaned = gsub(cleaned, &UPPER_SUP, "${1}supp");
    cleaned = gsub(cleaned, &SUP_SLASH_YEAR, "${1}supp$2");
    cleaned = gsub_guarded(
        cleaned,
        &SUPP_DASH_YEAR,
        |captures| format!("{}supp{}", &captures[1], &captures[3]),
        |text, matched| {
            text[matched.end()..]
                .chars()
                .next()
                .is_none_or(|next| next != '/' && !next.is_ascii_digit())
        },
    );

    // normalize_revision_language!
    cleaned = gsub(cleaned, &LETTER_REVISION_BARE, "$1 r");
    cleaned = gsub(cleaned, &TRAILING_R, "${1}r1");
    cleaned = gsub(cleaned, &REVISION_LANGUAGE, "$1 $2");

    // normalize_mr_translation_codes!
    cleaned = sub_cb(cleaned, &MR_TRANSLATION, |captures| {
        format!("{} {}", &captures[1], &captures[2])
    });
    cleaned = sub_cb(cleaned, &SPACED_TRANSLATION_TAIL, |captures| {
        format!("{} {}", &captures[1], &captures[2])
    });

    // convert_dashyear_to_edition!
    cleaned = gsub_guarded(
        cleaned,
        &DASH_YEAR,
        |captures| {
            let year: u32 = captures[2].parse().unwrap_or(0);
            if (1901..=2099).contains(&year) {
                format!("{}e{}", captures[1].to_uppercase(), year)
            } else {
                captures[0].to_string()
            }
        },
        |text, matched| {
            // `(?<![eE-])` and `(?<!e\d)`.
            if matched.start() == 0 {
                return true;
            }
            let before = text.as_bytes()[matched.start() - 1];
            if before == b'e' || before == b'E' || before == b'-' {
                return false;
            }
            if matched.start() >= 2 {
                let two_back = text.as_bytes()[matched.start() - 2];
                if two_back == b'e' && before.is_ascii_digit() {
                    return false;
                }
            }
            // `(?=\s|$)`.
            text[matched.end()..]
                .chars()
                .next()
                .is_none_or(char::is_whitespace)
        },
    );

    // revert_dashyear_for_series!
    cleaned = gsub_guarded(
        cleaned,
        &HANDBOOK_EDITION,
        |captures| format!("{}{}-{}", &captures[1], &captures[2], &captures[3]),
        ends_stage,
    );
    cleaned = gsub_guarded(
        cleaned,
        &OWMWP_DATE,
        |captures| {
            format!(
                "{}{}-{}-{}",
                &captures[1], &captures[2], &captures[3], &captures[4]
            )
        },
        ends_stage,
    );
    cleaned = gsub_guarded(
        cleaned,
        &REPORT_YEAR_RANGE,
        |captures| {
            let first: u32 = captures[3].parse().unwrap_or(0);
            let second: u32 = captures[4].parse().unwrap_or(0);
            if first < second {
                format!(
                    "{}{}{}-{}",
                    &captures[1], &captures[2], &captures[3], &captures[4]
                )
            } else {
                captures[0].to_string()
            }
        },
        ends_stage,
    );
    if cleaned.contains("CIRC") {
        cleaned = gsub_guarded(
            cleaned,
            &CIRC_SUPPLEMENT_RANGE,
            |captures| {
                format!(
                    "{}{}{}-{}",
                    &captures[1], &captures[2], &captures[3], &captures[4]
                )
            },
            ends_stage,
        );
    }

    // normalize_version_verbose!
    cleaned = gsub(cleaned, &DASH_VERBOSE_VERSION, ".ver$1");
    cleaned = gsub(cleaned, &VERBOSE_VERSION, "ver$1");
    cleaned = gsub(cleaned, &BARE_VERSION, "ver$1");

    // normalize_part_notation!
    cleaned = gsub(cleaned, &UPPER_P_PART, "$1 p$2");
    // `(\d+)` eats every digit it can, so the reference's `(?!\d{4}\b)` can
    // never fire — the bare pattern is equivalent.
    cleaned = gsub(cleaned, &LONE_PART_LETTER, "pt$2");
    cleaned = gsub(cleaned, &GLUED_PART, "$1 $2");

    // normalize_series_specific_spacing!
    cleaned = gsub(cleaned, &CRPL_BAND_SPACE, "$1 $2");
    cleaned = gsub(cleaned, &CRPL_BAND_SPACE_BARE, "$1 $2");
    cleaned = gsub_guarded(
        cleaned,
        &COMPOUND_VOLUME,
        |captures| format!("{} {}", &captures[1], &captures[2]),
        |text, matched| {
            text[matched.end()..]
                .chars()
                .next()
                .is_none_or(|next| next != '.' && !next.is_ascii_digit())
        },
    );

    // normalize_verbose_keywords!
    cleaned = gsub(cleaned, &SUPPL_KEYWORD, "${1}Suppl");
    cleaned = gsub(cleaned, &VERSION_KEYWORD, " ver $1");
    cleaned = gsub(cleaned, &REVISION_KEYWORD, " r");
    cleaned = gsub(cleaned, &PART_KEYWORD, "pt$1");
    cleaned = gsub_cb(cleaned, &ADD_KEYWORD, |captures| {
        format!("{} Add.", captures[1].to_uppercase())
    });
    cleaned = gsub(cleaned, &REV_KEYWORD, "${1}r$2");
    cleaned = gsub(cleaned, &REPORT_SEMICOLON, "RPT ");
    cleaned = gsub(cleaned, &REPORT_WORD, "RPT");

    // normalize_legacy_corpus_spellings!
    cleaned = gsub(cleaned, &DOT_DOT, ".");
    cleaned = gsub(cleaned, &TRAILING_ADD_DOT, ".add");
    if mr {
        cleaned = gsub(cleaned, &MR_GLUED_EDITION, "$1.e$2");
    }
    cleaned = gsub(cleaned, &TRAILING_UPD, "-upd1");

    Preprocessed { cleaned, mr }
}

/// Whether the match ends the stage (`(?=\s|$)`).
fn ends_stage(text: &str, matched: &Match) -> bool {
    text[matched.end()..]
        .chars()
        .next()
        .is_none_or(char::is_whitespace)
}

/// Whether a draft-stage token (`pd`, `wd`, `prd`) follows the match.
fn draft_stage_follows(tail: &str) -> bool {
    re(r"(?i)^(?:pd|wd|prd)\b").is_match(tail)
}

/// `Preprocessor#roman_to_arabic`.
fn roman_to_arabic(roman: &str) -> &str {
    match roman {
        "I" => "1",
        "II" => "2",
        "III" => "3",
        "IV" => "4",
        "V" => "5",
        "VI" => "6",
        "VII" => "7",
        "VIII" => "8",
        "IX" => "9",
        "X" => "10",
        other => other,
    }
}
