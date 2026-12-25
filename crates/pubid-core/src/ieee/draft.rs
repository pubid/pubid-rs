//! The IEEE draft designator (`Pubid::Ieee::Components::Draft`).
//!
//! A draft renders as `/D<version>[=<iso stage>[.<iter>]][.<revision>]
//! [date]` — the designator face — and parses back from the serialized
//! hash string (no leading slash). The month spellings normalize onto
//! the IEEE crawl abbreviation (`September` → `Sept`, `Sep` → `Sept`)
//! and the numeric month (`March` → `3`) drives the glued date faces.

use std::sync::LazyLock;

use regex::Regex;

/// Canonical month spellings (mirrors the gem's `CANONICAL_ABBREVIATIONS`).
pub const DRAFT_MONTH_CANONICAL: &[(&str, &str)] = &[
    ("January", "Jan"),
    ("February", "Feb"),
    ("March", "Mar"),
    ("April", "Apr"),
    ("June", "Jun"),
    ("July", "Jul"),
    ("August", "Aug"),
    ("September", "Sept"),
    ("October", "Oct"),
    ("November", "Nov"),
    ("December", "Dec"),
    ("Sep", "Sept"),
];

/// Month name → numeric month.
pub const DRAFT_MONTH_NAMES: &[(&str, &str)] = &[
    ("January", "1"),
    ("February", "2"),
    ("March", "3"),
    ("April", "4"),
    ("May", "5"),
    ("June", "6"),
    ("July", "7"),
    ("August", "8"),
    ("September", "9"),
    ("October", "10"),
    ("November", "11"),
    ("December", "12"),
    ("Jan", "1"),
    ("Feb", "2"),
    ("Mar", "3"),
    ("Apr", "4"),
    ("Jun", "6"),
    ("Jul", "7"),
    ("Aug", "8"),
    ("Sep", "9"),
    ("Sept", "9"),
    ("Oct", "10"),
    ("Nov", "11"),
    ("Dec", "12"),
];

/// Look up a month's numeric form (the name, verbatim).
pub fn draft_month_number(name: &str) -> Option<&'static str> {
    DRAFT_MONTH_NAMES
        .iter()
        .find(|(month, _)| *month == name)
        .map(|(_, number)| *number)
}

/// Look up a month's canonical abbreviation (`September` → `Sept`).
pub fn draft_month_canonical(name: &str) -> Option<&'static str> {
    DRAFT_MONTH_CANONICAL
        .iter()
        .find(|(month, _)| *month == name)
        .map(|(_, abbr)| *abbr)
}

/// The draft attrs the builder hands to the component.
#[derive(Debug, Clone, Default)]
pub struct DraftSpec {
    /// The designator version body (`3.0`, `14`, `ED1`).
    pub version: String,
    /// The revision tail.
    pub revision: Option<String>,
    /// The ISO/IEC stage word (`DIS`, `CD1`, `CDV`).
    pub iso_stage: Option<String>,
    /// The stage iteration (`3` of `=DIS.3`).
    pub iso_iteration: Option<String>,
    /// The month (name).
    pub month: Option<String>,
    /// The year.
    pub year: Option<String>,
    /// The day.
    pub day: Option<String>,
    /// The explicit comma-before-month flag (the `in attrs` distinction).
    pub comma_before_month: Option<bool>,
}

/// The parsed draft designator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeeeDraft {
    /// The version body.
    pub version: String,
    /// The revision tail.
    pub revision: Option<String>,
    /// The ISO/IEC stage word (the bare word — a doubled `D` strips).
    pub iso_stage: Option<String>,
    /// The stage iteration.
    pub iso_iteration: Option<String>,
    /// The month, numeric (`March` → `3`).
    pub month: Option<String>,
    /// The year.
    pub year: Option<String>,
    /// The day.
    pub day: Option<String>,
    /// The month spelling as printed (canonicalized).
    pub original_month: Option<String>,
    /// Whether the month prints comma-preceded.
    pub comma_before_month: bool,
    /// Whether the comma flag was stated explicitly.
    pub comma_before_month_set: bool,
}

fn compound_re() -> &'static Regex {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"=D?(PWI|NP|WD|CDV|FDIS|FCD|DIS|CD)(\d{1,2}[a-z]?)?(?:[.-](\d{1,2}[a-z]?))?(?:-(\d{4})(\d{2}))?$",
        )
        .expect("compound draft regex")
    });
    &RE
}

fn suffix_re() -> &'static Regex {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        let mut months: Vec<&str> = DRAFT_MONTH_NAMES.iter().map(|(m, _)| *m).collect();
        months.sort_by_key(|b| std::cmp::Reverse(b.len()));
        months.dedup();
        let alternation = months
            .iter()
            .map(|month| format!("{}\\.?", regex::escape(month)))
            .collect::<Vec<_>>()
            .join("|");
        Regex::new(&format!(
            r"(?:(, | )({alternation})(?: (\d{{1,2}}))?(?:, | )|, | )((?:19|20)\d{{2}}[a-z]{{0,2}})$"
        ))
        .expect("draft suffix regex")
    });
    &RE
}

impl IeeeDraft {
    /// Construct from a spec (the TS constructor semantics).
    pub fn from_spec(spec: DraftSpec) -> Self {
        // The doubled-D alias ("=DDIS") is notation: the stage is the
        // bare ISO/IEC token.
        let iso_stage = spec.iso_stage.map(|stage| {
            if let Some(rest) = stage.strip_prefix('D') {
                if ["PWI", "NP", "WD", "CD", "CDV", "DIS", "FDIS"].contains(&rest) {
                    return rest.to_string();
                }
            }
            stage
        });
        let original_month = spec.month.as_ref().map(|raw| {
            let trimmed = raw.trim_end_matches('.');
            draft_month_canonical(trimmed)
                .map(str::to_string)
                .unwrap_or_else(|| raw.clone())
        });
        let month = original_month.as_ref().map(|original| {
            draft_month_number(original)
                .map(str::to_string)
                .unwrap_or_else(|| original.clone())
        });
        let comma_before_month_set = spec.comma_before_month.is_some();
        Self {
            version: spec.version,
            revision: spec.revision,
            iso_stage,
            iso_iteration: spec.iso_iteration,
            month,
            year: spec.year,
            day: spec.day,
            original_month,
            comma_before_month: spec.comma_before_month.unwrap_or(false),
            comma_before_month_set,
        }
    }

    /// A bare designator (`/D<version>`).
    pub fn version_only(version: &str) -> Self {
        Self::from_spec(DraftSpec {
            version: version.to_string(),
            ..DraftSpec::default()
        })
    }

    /// `IeeeDraft.parse(value)`: parse a serialized draft string (with or
    /// without its leading slash).
    pub fn parse(value: &str) -> Option<Self> {
        if value.is_empty() {
            return None;
        }
        let mut body: &str = value;
        if let Some(rest) = body.strip_prefix("/D") {
            body = rest;
        } else if let Some(rest) = body.strip_prefix('/') {
            body = rest;
        } else if body.starts_with('D') && body.len() > 1 {
            body = &body[1..];
        }

        let mut iso_stage: Option<String> = None;
        let mut iso_iteration: Option<String> = None;
        let mut glue_year: Option<String> = None;
        let mut glue_month: Option<String> = None;

        if let Some(caps) = compound_re().captures(body) {
            let stage = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let digits = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            iso_stage = Some(format!("{stage}{digits}"));
            iso_iteration = caps.get(3).map(|m| m.as_str().to_string());
            glue_year = caps.get(4).map(|m| m.as_str().to_string());
            glue_month = caps.get(5).map(|m| m.as_str().to_string());
            body = &body[..caps.get(0).map(|m| m.start()).unwrap_or(0)];
        }

        let Some(caps) = suffix_re().captures(body) else {
            return Some(Self::from_spec(DraftSpec {
                version: body.to_string(),
                iso_stage,
                iso_iteration,
                year: glue_year,
                month: glue_month,
                ..DraftSpec::default()
            }));
        };

        let comma = caps.get(1).map(|m| m.as_str()) == Some(", ");
        Some(Self::from_spec(DraftSpec {
            version: body[..caps.get(0).map(|m| m.start()).unwrap_or(0)].to_string(),
            month: caps.get(2).map(|m| m.as_str().to_string()),
            day: caps.get(3).map(|m| m.as_str().to_string()),
            year: caps.get(4).map(|m| m.as_str().to_string()),
            comma_before_month: Some(comma),
            iso_stage,
            iso_iteration,
            ..DraftSpec::default()
        }))
    }

    /// The rendered designator (`/D3.0, March 2012`, `/D=FDIS-201008`).
    pub fn render(&self) -> String {
        // A version that already opens with a designator word ("ED4", an
        // ISO/IEC stage token such as "FDIS_March") renders verbatim.
        let designator_verbatim = version_verbatim_re().is_match(&self.version);
        let mut result = if designator_verbatim {
            format!("/{}", self.version)
        } else {
            format!("/D{}", self.version)
        };
        if let Some(stage) = &self.iso_stage {
            result.push('=');
            result.push_str(stage);
        }
        if self.iso_stage.is_some() {
            if let Some(iteration) = &self.iso_iteration {
                result.push('.');
                result.push_str(iteration);
            }
        }
        if let Some(revision) = &self.revision {
            result.push('.');
            result.push_str(revision);
        }
        if let Some(year) = &self.year {
            if self.iso_stage.is_some() {
                // The D= designator face dash-joins its date in IEEE's
                // convention: the year, and a draft month rides the
                // designator zero-padded ("D=FDIS-201008").
                result.push('-');
                result.push_str(year);
                if let Some(month) = &self.month {
                    result.push_str(&format!("{month:0>2}"));
                }
                return result;
            }
            if let Some(display_month) = &self.original_month {
                let use_comma_before = if self.comma_before_month_set {
                    self.comma_before_month
                } else {
                    display_month.chars().count() > 4 && display_month != "Sept"
                };
                result.push_str(if use_comma_before { ", " } else { " " });
                result.push_str(display_month);
                if let Some(day) = &self.day {
                    result.push(' ');
                    result.push_str(day);
                }
                result.push_str(
                    if display_month.chars().count() <= 4 || display_month == "Sept" {
                        " "
                    } else {
                        ", "
                    },
                );
                result.push_str(year);
            } else {
                // The year-only date joins with its comma.
                result.push_str(", ");
                result.push_str(year);
            }
        }
        result
    }
}

fn version_verbatim_re() -> &'static Regex {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(ED\d|(FDIS|FCD|CDV|DIS|CD|WD|PWI|NP))").expect("verbatim draft regex")
    });
    &RE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_renders_a_dated_draft() {
        let draft = IeeeDraft::parse("D3.0, March 2012").expect("parse");
        assert_eq!(draft.version, "3.0");
        assert_eq!(draft.original_month.as_deref(), Some("Mar"));
        assert_eq!(draft.month.as_deref(), Some("3"));
        assert_eq!(draft.year.as_deref(), Some("2012"));
        assert_eq!(draft.render(), "/D3.0, Mar 2012");
    }

    #[test]
    fn parses_a_stage_designator_with_glued_date() {
        let draft = IeeeDraft::parse("D=FDIS-201008").expect("parse");
        assert_eq!(draft.iso_stage.as_deref(), Some("FDIS"));
        assert_eq!(draft.year.as_deref(), Some("2010"));
        assert_eq!(draft.month.as_deref(), Some("08"));
        assert_eq!(draft.render(), "/D=FDIS-201008");
    }

    #[test]
    fn september_canonicalizes_to_sept() {
        let draft = IeeeDraft::parse("D08, September 2018").expect("parse");
        assert_eq!(draft.original_month.as_deref(), Some("Sept"));
        assert_eq!(draft.render(), "/D08, Sept 2018");
    }
}
