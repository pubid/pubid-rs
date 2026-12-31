//! The bsi renders, URN and `from_hash` (the gem's `renderer.rb`,
//! `urn_generator.rb` and lutaml `from_hash` dispatch; the pubid-ts
//! `model.ts` as their line-for-line template).

use serde_json::Value;

use super::{stage_by_code, stage_by_type_code, BsiBase, BsiIdentifier, BsiKind, BsiKind::*};
use crate::error::{Error, Result};
use crate::relation::{EqualityIgnored, Relation};

// ---------------------------------------------------------------------------
// Render helpers
// ---------------------------------------------------------------------------

fn pad2(value: u32) -> String {
    format!("{value:02}")
}

fn is_single_letter_edition(edition: &str) -> bool {
    edition.len() == 1 && edition.chars().all(|c| c.is_ascii_alphabetic())
}

/// `renderNumberWithParts`: number / second-number / part / subpart.
fn render_number_with_parts(id: &BsiIdentifier) -> String {
    let mut number_str = id.number.clone().unwrap_or_default();
    if let Some(second) = &id.second_number {
        number_str.push('/');
        number_str.push_str(second);
    }
    if let Some(part) = &id.part {
        number_str.push('-');
        number_str.push_str(part.trim());
    }
    if let Some(subpart) = &id.subpart {
        number_str.push('-');
        number_str.push_str(subpart.trim());
    }
    number_str
}

fn append_translation(result: &mut String, id: &BsiIdentifier) {
    if let Some(lang) = &id.translation_lang {
        result.push_str(&format!(" ({lang})"));
    } else if let Some(upper) = &id.translation_upper {
        result.push_str(&format!(" ({upper})"));
    }
}

fn append_date(result: &mut String, id: &BsiIdentifier) {
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
        if let Some(month) = id.month {
            result.push('-');
            result.push_str(&pad2(month));
        }
    }
}

/// `renderSingleIdentifier`: the British Standard face.
fn render_single_identifier(id: &BsiIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(id.publisher_body().to_string());
    if let Some(flex_prefix) = &id.flex_prefix {
        parts.push(flex_prefix.clone());
    } else if let Some(prefix) = &id.prefix {
        parts.push(prefix.clone());
    }

    if let Some(number) = &id.number {
        let mut number_str = number.clone();
        if let Some(second) = &id.second_number {
            number_str.push('/');
            number_str.push_str(second);
        }
        if let Some(revision) = &id.revision {
            number_str.push_str(id.revision_sep.as_deref().unwrap_or("-"));
            number_str.push('(');
            number_str.push_str(revision);
            number_str.push(')');
        }
        if let Some(part) = &id.part {
            let separator = if id.space_separated_part {
                " "
            } else if id.dotted_part {
                "."
            } else {
                "-"
            };
            number_str.push_str(separator);
            number_str.push_str(part.trim());
        }
        if let Some(subpart) = &id.subpart {
            number_str.push('-');
            number_str.push_str(subpart.trim());
        }
        // pubid#912 Tranche B — the slash sub-part face (BS 1673-5/5.1:1963).
        if let Some(slash_subpart) = &id.slash_subpart {
            number_str.push_str(slash_subpart);
        }
        if let Some(iteration) = &id.iteration {
            if !iteration.is_empty() {
                number_str.push('[');
                number_str.push_str(iteration);
                number_str.push(']');
            }
        }
        if let Some(code) = &id.supplement_code {
            number_str.push('/');
            number_str.push_str(code);
        }
        if let Some(part_id) = &id.part_id {
            number_str.push_str(":Part ");
            number_str.push_str(part_id);
        }
        if let Some(section_id) = &id.section_id {
            number_str.push_str(if id.space_separated_section { " " } else { ":" });
            number_str.push_str("Section ");
            number_str.push_str(section_id);
        }
        if let Some(group_id) = &id.group_id {
            number_str.push_str(":Group ");
            number_str.push_str(group_id);
        }
        parts.push(number_str);
    }

    let mut result = parts.join(" ");
    if let Some(print_code) = &id.print_code {
        result.push_str(id.print_code_sep.as_deref().unwrap_or(":"));
        result.push_str(print_code);
    }
    append_date(&mut result, id);
    if let Some(edition) = &id.edition {
        result.push_str(" v");
        result.push_str(edition);
    }
    append_translation(&mut result, id);
    if let Some(reaffirmation) = &id.reaffirmation_year {
        result.push_str(&format!(" (R{reaffirmation})"));
    }
    result
}

/// `renderWithTypeAbbr`: the DD / PD / PAS / TS faces.
fn render_with_type_abbr(abbr: &str, id: &BsiIdentifier) -> String {
    let number = if id.number.is_some() {
        render_number_with_parts(id)
    } else {
        String::new()
    };
    let mut result = if number.is_empty() {
        abbr.to_string()
    } else {
        format!("{abbr} {number}")
    };
    append_date(&mut result, id);
    if let Some(edition) = &id.edition {
        result.push_str(" v");
        result.push_str(edition);
    }
    append_translation(&mut result, id);
    result
}

fn render_electronic_book(id: &BsiIdentifier) -> String {
    let number = if id.number.is_some() {
        render_number_with_parts(id)
    } else {
        String::new()
    };
    let mut result = if number.is_empty() {
        "EP".to_string()
    } else {
        format!("EP {number}")
    };
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    if let Some(edition) = &id.edition {
        result.push_str(" Version ");
        result.push_str(edition);
    }
    result
}

fn render_aerospace(id: &BsiIdentifier) -> String {
    let mut parts = vec!["BS".to_string()];
    if let Some(prefix) = &id.prefix {
        parts.push(prefix.clone());
    }
    if let Some(number) = &id.number {
        let mut number_str = number.clone();
        if let Some(part) = &id.part {
            number_str.push_str(if id.space_separated_part { " " } else { "-" });
            number_str.push_str(part);
        }
        if let Some(subpart) = &id.subpart {
            number_str.push('-');
            number_str.push_str(subpart);
        }
        parts.push(number_str);
    }
    let mut result = parts.join(" ");
    if let Some(edition) = &id.edition {
        if is_single_letter_edition(edition) {
            result.push_str(edition);
        }
    }
    if let Some(print_code) = &id.print_code {
        result.push_str(id.print_code_sep.as_deref().unwrap_or(":"));
        result.push_str(print_code);
    }
    append_date(&mut result, id);
    if let Some(edition) = &id.edition {
        if !is_single_letter_edition(edition) {
            result.push_str(" v");
            result.push_str(edition);
        }
    }
    append_translation(&mut result, id);
    if let Some(reaffirmation) = &id.reaffirmation_year {
        result.push_str(&format!(" (R{reaffirmation})"));
    }
    result
}

fn render_flex(id: &BsiIdentifier) -> String {
    let mut parts = vec!["BSI Flex".to_string()];
    if id.number.is_some() {
        parts.push(render_number_with_parts(id));
    }
    let mut result = parts.join(" ");
    if let Some(edition) = &id.edition {
        result.push_str(" v");
        result.push_str(edition);
    }
    append_date(&mut result, id);
    result
}

fn render_index(id: &BsiIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(id.publisher_body().to_string());
    if let Some(number) = &id.number {
        parts.push(number.clone());
    }
    let mut result = parts.join(" ");
    if let Some(issue) = &id.issue_number {
        result.push_str(" Index Issue ");
        result.push_str(issue);
    } else if id.index_format.as_deref() == Some("colon") {
        result.push_str(":Index");
    } else {
        result.push_str(" Index");
    }
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_supplementary_index(id: &BsiIdentifier) -> String {
    let number = if id.number.is_some() {
        render_number_with_parts(id)
    } else {
        String::new()
    };
    let mut result = if number.is_empty() {
        "BS".to_string()
    } else {
        format!("BS {number}")
    };
    if let Some(date) = &id.date {
        result.push_str(" Supplementary Index:");
        result.push_str(date);
        if let Some(month) = id.month {
            result.push('-');
            result.push_str(&pad2(month));
        }
    }
    result
}

fn render_explanatory_supplement(id: &BsiIdentifier) -> String {
    let number = if id.number.is_some() {
        render_number_with_parts(id)
    } else {
        String::new()
    };
    let mut result = if number.is_empty() {
        "BS".to_string()
    } else {
        format!("BS {number}")
    };
    if let Some(date) = &id.date {
        result.push_str(":Explanatory Supplement:");
        result.push_str(date);
        if let Some(month) = id.month {
            result.push('-');
            result.push_str(&pad2(month));
        }
    }
    result
}

fn render_method(id: &BsiIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(id.publisher_body().to_string());
    if let Some(number) = &id.number {
        if let Some(part) = &id.part {
            parts.push(format!("{number}-{part}"));
        } else {
            parts.push(number.clone());
        }
    }
    let mut result = parts.join(" ");
    let method_code = id.method_code.as_deref().unwrap_or("");
    if let Some(to) = &id.method_to {
        result.push_str(&format!(":Methods {method_code} to {to}"));
    } else if let Some(and) = &id.method_and {
        result.push_str(&format!(":Methods {method_code} and {and}"));
    } else {
        result.push_str(&format!(
            ":{} {method_code}",
            if id.is_plural { "Methods" } else { "Method" }
        ));
    }
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_test_method(id: &BsiIdentifier) -> String {
    let mut result = format!("BS {}", id.number.clone().unwrap_or_default());
    if let (Some(series), Some(test_id)) = (&id.test_series, &id.test_id) {
        result.push_str(&format!(":{series}:{test_id}"));
    }
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_section(id: &BsiIdentifier) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(id.publisher_body().to_string());
    if let Some(number) = &id.number {
        parts.push(number.clone());
    }
    let mut result = parts.join(" ");
    let section_id = id.section_id.as_deref().unwrap_or("");
    if id.section_format.as_deref() == Some("colon") {
        result.push_str(&format!(":Section {section_id}"));
    } else {
        result.push_str(&format!(" Section {section_id}"));
    }
    // pubid#912 Tranche B — the Chapter suffix (BS 1133 Section 7 Chapter 7.5:1981).
    if let Some(chapter_id) = &id.chapter_id {
        result.push_str(&format!(" Chapter {chapter_id}"));
    }
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_detailed_specification(id: &BsiIdentifier) -> String {
    let mut result = format!("BS {}", id.number.clone().unwrap_or_default());
    if let Some(spec_code) = &id.spec_code {
        result.push(' ');
        result.push_str(spec_code);
    }
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_disc(id: &BsiIdentifier) -> String {
    let mut number_str = id.number.clone().unwrap_or_default();
    if let Some(part) = &id.part {
        number_str.push('-');
        number_str.push_str(part.trim());
    }
    let tail = if number_str.is_empty() {
        String::new()
    } else {
        format!("PD {number_str}")
    };
    let mut result = if tail.is_empty() {
        "DISC".to_string()
    } else {
        format!("DISC {tail}")
    };
    if let Some(date) = &id.date {
        result.push(':');
        result.push_str(date);
    }
    result
}

fn render_standalone_amendment(id: &BsiIdentifier) -> String {
    let number = id.number.clone().unwrap_or_default();
    let base = if id.corrigendum {
        format!("AMD Corrigendum {number}")
    } else {
        format!("AMD {number}")
    };
    if id.parenthesized {
        format!("({base})")
    } else {
        base
    }
}

fn render_committee_document(id: &BsiIdentifier) -> String {
    let number = id.number.clone().unwrap_or_default();
    let date_part = match &id.date {
        Some(date) => {
            let tail: String = date
                .chars()
                .rev()
                .take(2)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            format!("{tail}/")
        }
        None => String::new(),
    };
    let tail = if id.dc_tail.as_deref() == Some("DC") {
        "DC".to_string()
    } else if id.dc_prefix.is_some() {
        String::new()
    } else {
        " DC".to_string()
    };
    format!(
        "{}{}{}{}",
        id.dc_prefix.clone().unwrap_or_default(),
        date_part,
        number,
        tail
    )
}

fn render_supplement_document(id: &BsiIdentifier) -> String {
    let base_str = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    let separator = id.separator.as_deref().unwrap_or(":");
    if let Some(word) = &id.supplement_word {
        if !word.is_empty() {
            let mut result = format!("{base_str}{separator}{word}");
            if let Some(number) = &id.supplement_number {
                if !number.is_empty() {
                    result.push(' ');
                    result.push_str(number);
                }
            }
            if let Some(iteration) = &id.iteration {
                if !iteration.is_empty() {
                    result.push_str(" [");
                    result.push_str(iteration);
                    result.push(']');
                }
            }
            if let Some(year) = id.supplement_year {
                result.push(':');
                result.push_str(&year.to_string());
            }
            return result;
        }
    }
    if id.reverse_format {
        let no = if id.supplement_type.as_deref() == Some("No.") {
            "No. "
        } else {
            ""
        };
        return format!(
            "Supplement {no}{} ({}) to {base_str}",
            id.supplement_number.as_deref().unwrap_or(""),
            id.supplement_year
                .map(|y| y.to_string())
                .unwrap_or_default()
        );
    }
    let ordinal = id.supplement_number.as_deref().unwrap_or("");
    let word = if id.supplement_type.as_deref() == Some("No.") {
        "Supplement No."
    } else {
        "Supplement"
    };
    let head = if ordinal.is_empty() {
        word.to_string()
    } else {
        format!("{word} {ordinal}")
    };
    format!(
        "{base_str}{separator}{head}:{}",
        id.supplement_year
            .map(|y| y.to_string())
            .unwrap_or_default()
    )
}

fn render_addendum_document(id: &BsiIdentifier) -> String {
    let base_str = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    let base_has_year = base_str
        .rsplit_once(':')
        .is_some_and(|(_, tail)| tail.len() == 4 && tail.chars().all(|c| c.is_ascii_digit()));
    let sep: String = if id.separator.as_deref() == Some(":") || id.separator.is_none() {
        if id.separator.as_deref() == Some(":") {
            ":".to_string()
        } else if base_has_year {
            // The default ":" is kept unless the base itself already
            // prints a year and no other four-digit-year colon is present.
            " ".to_string()
        } else {
            ":".to_string()
        }
    } else if base_has_year && !contains_four_digit_year(&base_str) {
        " ".to_string()
    } else {
        id.separator.clone().unwrap_or_else(|| ":".to_string())
    };
    let no = match id.addendum_type.as_deref() {
        Some("") | None => String::new(),
        Some(token) => format!(" {token}"),
    };
    let mut result = format!(
        "{base_str}{sep}Addendum{no} {}",
        id.addendum_number.as_deref().unwrap_or("")
    );
    if let Some(year) = id.addendum_year {
        result.push(':');
        result.push_str(&year.to_string());
    }
    result
}

/// `/\d{4}:/`: whether the string carries a four-digit year colon.
fn contains_four_digit_year(text: &str) -> bool {
    let bytes = text.as_bytes();
    for index in 0..bytes.len() {
        if index + 5 <= bytes.len()
            && bytes[index..index + 4].iter().all(u8::is_ascii_digit)
            && bytes[index + 4] == b':'
        {
            return true;
        }
    }
    false
}

fn render_bundled_identifier(id: &BsiIdentifier) -> String {
    if id.identifiers.is_empty() {
        return String::new();
    }
    if let Some(bundle_type) = &id.bundle_type {
        let base_id = &id.identifiers[0];
        let mut parts_list = String::new();
        for (index, member) in id.identifiers[1..].iter().enumerate() {
            let token = member.part.clone().unwrap_or_else(|| member.to_human());
            if index == 0 {
                parts_list.push_str(&token);
            } else {
                let separator = id
                    .separators
                    .get(index - 1)
                    .cloned()
                    .unwrap_or_else(|| " and ".to_string());
                parts_list.push_str(&separator);
                parts_list.push_str(&token);
            }
        }
        let base_human = base_id.to_human();
        let base_head = match base_human.find(':') {
            Some(position) => base_human[..position].to_string(),
            None => base_human,
        };
        let mut result = format!("{base_head}:{bundle_type} {parts_list}");
        if let Some(year) = &id.common_year {
            result.push(':');
            result.push_str(year);
        }
        return result;
    }
    let mut parts: Vec<String> = Vec::new();
    for (index, member) in id.identifiers.iter().enumerate() {
        if index == 0 || member.explicit_publisher {
            parts.push(member.to_human());
        } else if member.explicit_prefix {
            let mut abbrev = String::new();
            if let Some(prefix) = &member.prefix {
                if !prefix.is_empty() {
                    abbrev.push_str(prefix);
                }
            }
            if let Some(number) = &member.number {
                if !abbrev.is_empty() {
                    abbrev.push(' ');
                }
                abbrev.push_str(number);
            }
            if let Some(part) = &member.part {
                abbrev.push('-');
                abbrev.push_str(part);
            }
            parts.push(abbrev);
        } else {
            let mut abbrev = member.number.clone().unwrap_or_default();
            if let Some(part) = &member.part {
                abbrev.push('-');
                abbrev.push_str(part);
            }
            parts.push(abbrev);
        }
        if index < id.identifiers.len() - 1 {
            let separator = id
                .separators
                .get(index)
                .cloned()
                .unwrap_or_else(|| " and ".to_string());
            parts.push(separator);
        }
    }
    let mut result = parts.join("");
    if let Some(year) = &id.common_year {
        let suffix = format!(":{year}");
        if !result.ends_with(&suffix) {
            result.push_str(&suffix);
        }
    }
    result
}

fn render_set(id: &BsiIdentifier) -> String {
    id.identifiers
        .iter()
        .map(BsiIdentifier::to_human)
        .collect::<Vec<_>>()
        .join(" + ")
}

fn render_amendment(id: &BsiIdentifier) -> String {
    let base = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    if id.amd_suffix_form {
        let number = id.number.clone().unwrap_or_default();
        let suffix = if !number.is_empty() && number.chars().all(|c| c.is_ascii_uppercase()) {
            format!(" AMD {number}")
        } else {
            format!(" AMD{number}")
        };
        if base.is_empty() {
            return suffix.trim_start().to_string();
        }
        return format!("{base}{suffix}");
    }
    let mut compact = format!(
        "{}A{}",
        // The standalone supplement wrapper prints behind its slash
        // (the compiled `bsi_pfs` twin's renderer). The coded corpus
        // prints no top-level amendment: its members ride the
        // consolidated run, where `render_consolidated` holds their own
        // separator.
        id.separator.as_deref().unwrap_or("/"),
        id.number.as_deref().unwrap_or("")
    );
    if let Some(year) = &id.year {
        compact.push(':');
        compact.push_str(year);
    }
    format!("{base}{compact}")
}

fn render_corrigendum(id: &BsiIdentifier) -> String {
    let mut result = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    // The standalone supplement wrapper's slash join (see
    // `render_amendment`).
    result.push_str(id.separator.as_deref().unwrap_or("/"));
    result.push('C');
    if let Some(number) = &id.number {
        result.push_str(number);
    }
    if let Some(year) = &id.year {
        result.push(':');
        result.push_str(year);
    }
    result
}

fn strip_expert_commentary_tail(base: &str) -> String {
    // / (Expert Commentary|ExComm(\s*\(.*\))?)$/
    const FULL: &str = " Expert Commentary";
    if let Some(stripped) = base.strip_suffix(FULL) {
        return stripped.to_string();
    }
    if let Some(position) = base.rfind(" ExComm") {
        let tail = &base[position + " ExComm".len()..];
        if tail.is_empty() {
            return base[..position].to_string();
        }
        // ExComm (…): the tail starts with an optional whitespace run then
        // a parenthesised group that ends the string.
        let trimmed = tail.trim_start();
        if trimmed.starts_with('(')
            && trimmed.ends_with(')')
            && !trimmed[1..trimmed.len() - 1].contains(')')
        {
            return base[..position].to_string();
        }
    }
    base.to_string()
}

fn render_expert_commentary(id: &BsiIdentifier) -> String {
    let base = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    let base_str = strip_expert_commentary_tail(&base);
    match id.format.as_deref() {
        Some("full") => format!("{base_str} Expert Commentary"),
        Some("abbr_with_topic") => {
            format!("{base_str} ExComm ({})", id.topic.as_deref().unwrap_or(""))
        }
        _ => format!("{base_str} ExComm"),
    }
}

fn render_value_added_publication(id: &BsiIdentifier) -> String {
    let base = id
        .base
        .as_ref()
        .map(|base| base.to_human())
        .unwrap_or_default();
    match id.format.as_deref() {
        Some("TC") => format!("{base} - TC"),
        Some("PDF") => format!("{base} PDF"),
        Some("BOOK") => format!("{base} BOOK"),
        _ => base,
    }
}

fn render_national_annex(id: &BsiIdentifier) -> String {
    let mut result = "NA".to_string();
    for supplement in &id.na_supplements {
        match supplement.kind {
            Amendment => {
                let number = supplement.number.as_deref().unwrap_or("");
                let year = supplement.year.as_deref().unwrap_or("");
                if supplement.year.is_some() {
                    result.push_str(&format!("+A{number}:{year}"));
                } else {
                    result.push_str(&format!("+A{number}"));
                }
            }
            Corrigendum => {
                let number = supplement.number.as_deref().unwrap_or("");
                let year = supplement.year.as_deref().unwrap_or("");
                if supplement.year.is_some() {
                    result.push_str(&format!("+C{number}:{year}"));
                } else {
                    result.push_str(&format!("+C{number}"));
                }
            }
            _ => {}
        }
    }
    result.push_str(" to ");
    match &id.base {
        Some(base) => result.push_str(&base.to_human()),
        None => result.push_str(&render_single_identifier(id)),
    }
    result
}

fn render_adopted(id: &BsiIdentifier) -> String {
    let mut result = id.publisher_body().to_string();
    if let Some(base) = &id.base {
        result.push(' ');
        result.push_str(&base.to_human());
    }
    if let Some(edition) = &id.edition {
        result.push_str(" ED");
        result.push_str(edition);
    }
    if let Some(reaffirmation) = &id.reaffirmation_year {
        result.push_str(&format!(" (R{reaffirmation})"));
    }
    if let Some(lang) = &id.translation_lang {
        result.push_str(&match id.translation_suffix_type.as_deref() {
            Some("version") => format!(" ({lang} version)"),
            Some("Translation") => format!(" ({lang} Translation)"),
            _ => format!(" ({lang})"),
        });
    } else if let Some(upper) = &id.translation_upper {
        result.push_str(&match id.translation_suffix_type.as_deref() {
            Some("Translation") => format!(" ({upper} Translation)"),
            _ => format!(" ({upper})"),
        });
    }
    if id.expert_commentary {
        match &id.expert_commentary_topic {
            Some(topic) => result.push_str(&format!(" ExComm ({topic})")),
            None => result.push_str(" ExComm"),
        }
    }
    result
}

fn render_consolidated(id: &BsiIdentifier) -> String {
    let Some(base_id) = id.identifiers.first() else {
        return String::new();
    };
    let mut result = base_id.to_human();
    // Strip the trailing wrappers the consolidated render re-adds below.
    for suffix in [" ExComm", " - TC", " PDF"] {
        if result.ends_with(suffix) {
            result.truncate(result.len() - suffix.len());
        }
    }
    if let Some(position) = result.rfind(" ExComm (") {
        if result.ends_with(')') {
            result.truncate(position);
        }
    }
    if result.ends_with(')') {
        if let Some(position) = result.rfind(" (") {
            let inside = &result[position + 2..result.len() - 1];
            if !inside.is_empty()
                && inside
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase())
                && inside.chars().all(|c| c.is_ascii_lowercase())
            {
                result.truncate(position);
            }
        }
    }

    for supplement in &id.identifiers[1..] {
        match supplement.kind {
            Amendment => {
                if supplement.amd_suffix_form {
                    let number = supplement.number.clone().unwrap_or_default();
                    if !number.is_empty() && number.chars().all(|c| c.is_ascii_uppercase()) {
                        result.push_str(&format!(" AMD {number}"));
                    } else {
                        result.push_str(&format!(" AMD{number}"));
                    }
                } else {
                    result.push_str(supplement.separator.as_deref().unwrap_or("+"));
                    result.push('A');
                    result.push_str(supplement.number.as_deref().unwrap_or(""));
                    if let Some(year) = &supplement.year {
                        result.push(':');
                        result.push_str(year);
                    }
                }
            }
            Corrigendum => {
                result.push_str(supplement.separator.as_deref().unwrap_or("+"));
                result.push('C');
                if let Some(number) = &supplement.number {
                    result.push_str(number);
                }
                if let Some(year) = &supplement.year {
                    result.push(':');
                    result.push_str(year);
                }
            }
            _ => result.push_str(&supplement.to_human()),
        }
    }
    result
}

impl BsiIdentifier {
    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        match self.kind {
            Identifier | BritishStandard => render_single_identifier(self),
            DraftDocument => render_with_type_abbr("DD", self),
            PublishedDocument => render_with_type_abbr("PD", self),
            PubliclyAvailableSpecification => render_with_type_abbr("PAS", self),
            TechnicalSpecification => render_with_type_abbr("TS", self),
            ElectronicBook => render_electronic_book(self),
            AerospaceStandard => render_aerospace(self),
            Flex => render_flex(self),
            Index => render_index(self),
            SupplementaryIndex => render_supplementary_index(self),
            ExplanatorySupplement => render_explanatory_supplement(self),
            Method => render_method(self),
            TestMethod => render_test_method(self),
            Section => render_section(self),
            DetailedSpecification => render_detailed_specification(self),
            Disc => render_disc(self),
            StandaloneAmendment => render_standalone_amendment(self),
            CommitteeDocument => render_committee_document(self),
            SupplementDocument => render_supplement_document(self),
            AddendumDocument => render_addendum_document(self),
            BundledIdentifier => render_bundled_identifier(self),
            Set => render_set(self),
            Amendment => render_amendment(self),
            Corrigendum => render_corrigendum(self),
            ExpertCommentary => render_expert_commentary(self),
            ValueAddedPublication => render_value_added_publication(self),
            NationalAnnex => render_national_annex(self),
            AdoptedEuropeanNorm | AdoptedInternationalStandard => render_adopted(self),
            ConsolidatedIdentifier => render_consolidated(self),
        }
    }
}

// ---------------------------------------------------------------------------
// The URN
// ---------------------------------------------------------------------------

/// `deepIdentity`: the node the URN's identity reads from — walks
/// `base`/`adopted` (a foreign adopted document), then `identifiers[0]`,
/// then the node's own `number`.
fn deep_identity(hash: &Value) -> Option<&Value> {
    let object = hash.as_object()?;
    for key in ["base", "adopted"] {
        if let Some(next) = object.get(key) {
            if next.is_object() {
                if let Some(found) = deep_identity(next) {
                    return Some(found);
                }
            }
        }
    }
    if let Some(members) = object.get("identifiers").and_then(Value::as_array) {
        if let Some(first) = members.first() {
            if let Some(found) = deep_identity(first) {
                return Some(found);
            }
        }
    }
    if object.contains_key("number") {
        return Some(hash);
    }
    None
}

fn hash_text(hash: &Value, key: &str) -> Option<String> {
    hash.get(key).and_then(Value::as_str).map(str::to_string)
}

/// pubid#912 Tranche B — the publisher a BSI wrapper delegates to
/// (`base&.publisher`, or the first member of a consolidated bundle), read
/// off the canonical hash so a CP-based supplement keys under
/// `urn:bsi:cp:…` rather than the wrapper's default `bs`.
fn delegated_publisher(hash: &Value) -> Option<String> {
    let object = hash.as_object()?;
    for key in ["base", "adopted"] {
        if let Some(next) = object.get(key) {
            if next.is_object() {
                if let Some(found) = delegated_publisher(next) {
                    return Some(found);
                }
            }
        }
    }
    if let Some(members) = object.get("identifiers").and_then(Value::as_array) {
        if let Some(first) = members.first() {
            if let Some(found) = delegated_publisher(first) {
                return Some(found);
            }
        }
    }
    object
        .get("publisher")
        .and_then(|publisher| publisher.get("body"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// One supplement member's URN chain: `:amd:` (amendment) or `:cor:`
/// (corrigendum), the ordinal and the year.
fn supplement_urn_chain(urn: &mut String, supplement: &BsiIdentifier) {
    match supplement.kind {
        Amendment => urn.push_str(":amd:"),
        Corrigendum => urn.push_str(":cor:"),
        _ => return,
    }
    urn.push_str(supplement.number.as_deref().unwrap_or(""));
    if let Some(year) = &supplement.year {
        urn.push(':');
        urn.push_str(year);
    }
}

fn consolidated_urn(id: &BsiIdentifier) -> Option<String> {
    let base = id.identifiers.first()?;
    let mut urn = base.to_urn();
    for supplement in &id.identifiers[1..] {
        supplement_urn_chain(&mut urn, supplement);
    }
    Some(urn)
}

/// A standalone supplement wrapper's URN: the base document's own URN
/// then its chain (the compiled `bsi_pfs` twin prints this shape; the
/// coded corpus prints no top-level amendment — its supplements ride the
/// consolidated bundle, whose members get the same chain above).
fn standalone_supplement_urn(id: &BsiIdentifier) -> String {
    let mut urn = match id.base.as_deref() {
        Some(BsiBase::Bsi(base)) => base.to_urn(),
        Some(BsiBase::Foreign(base)) => base.to_urn().unwrap_or_default(),
        None => format!("urn:bsi:{}", id.publisher_body().to_lowercase()),
    };
    supplement_urn_chain(&mut urn, id);
    urn
}

impl BsiIdentifier {
    /// The official BSI URN (`urn:bsi:…`).
    pub fn to_urn(&self) -> String {
        if self.kind == ConsolidatedIdentifier {
            return consolidated_urn(self).unwrap_or_default();
        }
        if matches!(self.kind, Amendment | Corrigendum) {
            return standalone_supplement_urn(self);
        }
        let mut parts: Vec<String> = vec!["urn".to_string(), "bsi".to_string()];
        let publisher_body = if matches!(
            self.kind,
            SupplementDocument | AddendumDocument | ExpertCommentary | ValueAddedPublication
        ) {
            delegated_publisher(&self.to_hash())
                .unwrap_or_else(|| self.publisher_body().to_string())
        } else {
            self.publisher_body().to_string()
        };
        parts.push(publisher_body.to_lowercase());
        if let Some(prefix) = &self.prefix {
            parts.push(prefix.to_lowercase());
        }
        if let Some(flex_prefix) = &self.flex_prefix {
            parts.push(flex_prefix.to_lowercase());
        }

        let hash = self.to_hash();
        let root = deep_identity(&hash).unwrap_or(&hash);

        let urn_number = self.number.clone().or_else(|| hash_text(root, "number"));
        if let Some(number) = urn_number {
            let mut number = number;
            if let Some(iteration) = &self.iteration {
                if !iteration.is_empty() {
                    number.push('[');
                    number.push_str(iteration);
                    number.push(']');
                }
            }
            parts.push(number);
        }

        if let Some(part) = self.part.clone().or_else(|| hash_text(root, "part")) {
            parts.push(format!("-{part}"));
        }
        if let Some(subpart) = self.subpart.clone().or_else(|| hash_text(root, "subpart")) {
            parts.push(format!("-{subpart}"));
        }
        if let Some(second) = &self.second_number {
            parts.push(format!("/{second}"));
        }
        if let Some(date) = self.date.clone().or_else(|| hash_text(root, "year")) {
            parts.push(date);
        }
        if let Some(month) = self.month {
            parts.push(pad2(month));
        }
        if let Some(edition) = &self.edition {
            parts.push(format!("v{edition}"));
        }
        if let Some(lang) = &self.translation_lang {
            parts.push(lang.to_lowercase());
        } else if let Some(upper) = &self.translation_upper {
            parts.push(upper.to_lowercase());
        }
        if let Some(stage) = self.stage {
            if stage.code != "pubbs" {
                parts.push(stage.type_code.to_string());
                parts.push(format!("stage.{}", stage.stage_code));
            }
        }
        parts.join(":")
    }
}

// ---------------------------------------------------------------------------
// from_hash
// ---------------------------------------------------------------------------

fn hash_bool(hash: &Value, key: &str) -> bool {
    hash.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// The nested `base` of a wrapper: a BSI identifier or the foreign
/// adopted document (the shared [`crate::conformance::Identifier`]
/// dispatch).
fn base_from_hash(hash: &Value) -> Result<BsiBase> {
    let tag = hash.get("_type").and_then(Value::as_str).unwrap_or("");
    if tag.starts_with(super::KIND_PREFIX) {
        Ok(BsiBase::Bsi(Box::new(BsiIdentifier::from_hash(hash)?)))
    } else {
        Ok(BsiBase::Foreign(Box::new(
            crate::conformance::Identifier::from_hash(hash)?,
        )))
    }
}

fn publisher_from_hash(hash: &Value) -> Option<String> {
    match hash.get("publisher") {
        Some(Value::Object(object)) => object
            .get("body")
            .and_then(Value::as_str)
            .map(str::to_string),
        Some(Value::String(text)) => Some(text.clone()),
        _ => None,
    }
}

fn identifiers_from_hash(hash: &Value) -> Result<Vec<BsiIdentifier>> {
    let mut identifiers = Vec::new();
    if let Some(items) = hash.get("identifiers").and_then(Value::as_array) {
        for item in items {
            identifiers.push(BsiIdentifier::from_hash(item)?);
        }
    }
    Ok(identifiers)
}

fn separators_from_hash(hash: &Value) -> Vec<String> {
    hash.get("separators")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

impl BsiIdentifier {
    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash.get("_type").and_then(Value::as_str).unwrap_or("");
        let kind = BsiKind::from_type_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("unknown bsi _type {tag:?}"),
        })?;
        let mut identifier = BsiIdentifier::empty(kind);

        identifier.stage = hash
            .get("typed_stage")
            .and_then(Value::as_object)
            .and_then(|typed| typed.get("code"))
            .and_then(Value::as_str)
            .and_then(stage_by_code)
            .or_else(|| {
                hash.get("type")
                    .and_then(Value::as_object)
                    .and_then(|typed| typed.get("type_code"))
                    .and_then(Value::as_str)
                    .and_then(stage_by_type_code)
            });

        identifier.publisher = publisher_from_hash(hash);
        let read = |field: &str| hash.get(field).and_then(Value::as_str).map(str::to_string);
        identifier.prefix = read("prefix");
        identifier.flex_prefix = read("flex_prefix");
        identifier.number = read("number");
        identifier.iteration = read("iteration");
        identifier.part = read("part");
        identifier.subpart = read("subpart");
        identifier.group_id = read("group_id");
        identifier.part_id = read("part_id");
        identifier.section_id = read("section_id");
        identifier.space_separated_section = hash_bool(hash, "space_separated_section");
        identifier.second_number = hash
            .get("second_number")
            .and_then(Value::as_object)
            .and_then(|second| second.get("value"))
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.date = read("year");
        identifier.edition = read("edition");
        identifier.month = hash.get("month").and_then(Value::as_u64).map(|m| m as u32);
        identifier.translation_lang = read("translation_lang");
        identifier.translation_upper = read("translation_upper");
        identifier.explicit_prefix = hash_bool(hash, "explicit_prefix");
        identifier.explicit_publisher = hash_bool(hash, "explicit_publisher");
        identifier.space_separated_part = hash_bool(hash, "space_separated_part");
        identifier.supplement_code = read("supplement_code");
        identifier.print_code = read("print_code");
        identifier.print_code_sep = read("print_code_sep");
        identifier.revision = read("revision");
        identifier.revision_sep = read("revision_sep");
        identifier.dotted_part = hash_bool(hash, "dotted_part");
        identifier.slash_subpart = read("slash_subpart");
        identifier.reaffirmation_year = read("reaffirmation_year");
        identifier.issue_number = read("issue_number");
        identifier.index_format = read("index_format");
        identifier.method_code = read("method_code");
        identifier.method_to = read("method_to");
        identifier.method_and = read("method_and");
        identifier.is_plural = hash_bool(hash, "is_plural");
        identifier.test_series = read("test_series");
        identifier.test_id = read("test_id");
        identifier.section_format = read("section_format");
        identifier.chapter_id = read("chapter_id");
        identifier.dc_tail = read("dc_tail");
        identifier.dc_prefix = read("dc_prefix");
        identifier.spec_code = hash
            .get("spec_code")
            .and_then(Value::as_object)
            .and_then(|code| code.get("value"))
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.corrigendum = hash_bool(hash, "corrigendum");
        identifier.parenthesized = hash_bool(hash, "parenthesized");
        identifier.supplement_number = read("supplement_number");
        identifier.supplement_year = hash.get("supplement_year").and_then(Value::as_i64);
        // The reference's default supplement/addendum type is `No.` and
        // the default separator `:`: a hash that omits them rebuilds
        // with the defaults (the canonical hash drops a default, so the
        // round trip is unchanged).
        identifier.supplement_type = read("supplement_type").or_else(|| {
            if kind == SupplementDocument {
                Some("No.".to_string())
            } else {
                None
            }
        });
        identifier.reverse_format = hash_bool(hash, "reverse_format");
        identifier.separator = read("separator").or_else(|| {
            if matches!(kind, SupplementDocument | AddendumDocument) {
                Some(":".to_string())
            } else {
                None
            }
        });
        identifier.supplement_word = read("supplement_word");
        identifier.addendum_number = read("addendum_number");
        identifier.addendum_year = hash.get("addendum_year").and_then(Value::as_i64);
        identifier.addendum_type = read("addendum_type").or_else(|| {
            if kind == AddendumDocument {
                Some("No.".to_string())
            } else {
                None
            }
        });
        identifier.bundle_type = read("bundle_type");
        identifier.common_year = hash
            .get("common_year")
            .and_then(Value::as_object)
            .and_then(|year| year.get("year"))
            .and_then(Value::as_str)
            .map(str::to_string);
        identifier.identifiers = identifiers_from_hash(hash)?;
        identifier.separators = separators_from_hash(hash);
        if let Some(edges) = hash.get("relations").and_then(Value::as_array) {
            let mut relations = Vec::new();
            for edge in edges {
                relations.push(Relation::from_hash(edge)?);
            }
            identifier.relations = EqualityIgnored(relations);
        }
        identifier.base = match hash.get("base") {
            Some(base) if base.is_object() => Some(Box::new(base_from_hash(base)?)),
            _ => None,
        };
        identifier.format = read("format");
        identifier.topic = read("topic");
        if let Some(items) = hash.get("na_supplements").and_then(Value::as_array) {
            let mut supplements = Vec::new();
            for item in items {
                supplements.push(BsiIdentifier::from_hash(item)?);
            }
            identifier.na_supplements = supplements;
        }
        identifier.translation_suffix_type = read("translation_suffix_type");
        identifier.expert_commentary = hash_bool(hash, "expert_commentary");
        identifier.expert_commentary_topic = read("expert_commentary_topic");
        identifier.amd_suffix_form = hash_bool(hash, "amd_suffix_form");
        identifier.year = read("year").filter(|_| matches!(kind, Amendment | Corrigendum));

        // An amendment's `year` was read above; for the other kinds the
        // `year` key is the publication date. Keep both consistent.
        if matches!(kind, Amendment | Corrigendum) {
            identifier.date = None;
        }

        Ok(identifier)
    }
}
