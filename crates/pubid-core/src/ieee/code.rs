//! The IEEE code split (`Pubid::Ieee::Components::Code`).
//!
//! A code string (`C135.14`, `802.3`, `7.4-3-2`) splits into prefix /
//! number / parts / original separator; the printed face keeps the
//! separators each part was printed with, and the canonical face
//! renders one uniform separator (the face the URN reads). The
//! separator fallback rules match pubid-ts `IeeeCode.renderCode`.

/// The parsed code components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IeeeCode {
    /// The leading uppercase letter (the `C` of `C135`), when present.
    pub prefix: Option<String>,
    /// The main number.
    pub number: String,
    /// The dotted/dashed parts after the number.
    pub parts: Vec<String>,
    /// The separator the source printed before the parts (`.` or `-`).
    pub original_separator: Option<String>,
    /// The separators AS PRINTED, one per part boundary (a code may mix
    /// them: `7.4-3-2`).
    pub original_separators: Option<Vec<String>>,
}

impl IeeeCode {
    /// `IeeeCode.parse(codeStr)`: split a code string; `None` for the
    /// empty string.
    pub fn parse(code: &str) -> Option<Self> {
        if code.is_empty() {
            return None;
        }
        let mut chars = code.chars();
        let prefix = chars
            .next()
            .filter(|c| c.is_ascii_uppercase())
            .map(|c| c.to_string());
        let remainder = match &prefix {
            Some(prefix) => &code[prefix.len()..],
            None => code,
        };
        let separator = if remainder.contains('.') {
            Some(".")
        } else if remainder.contains('-') {
            Some("-")
        } else {
            None
        };
        let mut components = remainder
            .split(['.', '-'])
            .map(str::to_string)
            .collect::<Vec<_>>();
        let number = if components.is_empty() {
            String::new()
        } else {
            components.remove(0)
        };
        let separators = remainder
            .chars()
            .filter(|c| *c == '.' || *c == '-')
            .map(|c| c.to_string())
            .collect::<Vec<_>>();
        let original_separators = if separators.len() == components.len() && !separators.is_empty()
        {
            Some(separators)
        } else {
            None
        };
        Some(Self {
            prefix,
            number,
            parts: components,
            original_separator: separator.map(str::to_string),
            original_separators,
        })
    }

    /// Build from the canonical columns (`prefix`/`number`/`parts`/
    /// `separator`) — the from-hash rebuild (uniform separator only).
    pub fn from_columns(
        prefix: Option<String>,
        number: String,
        parts: Vec<String>,
        separator: Option<String>,
    ) -> Self {
        Self {
            prefix,
            number,
            parts,
            original_separator: separator,
            original_separators: None,
        }
    }

    /// The printed face: keeps the separator each part was printed with.
    pub fn render(&self) -> String {
        self.render_code(true)
    }

    /// The canonical face: one uniform separator across every part
    /// boundary — the face the URN segment, the joint IEEE/ISO faces and
    /// the reassembled PSI code render.
    pub fn canonical_render(&self) -> String {
        self.render_code(false)
    }

    fn render_code(&self, per_part: bool) -> String {
        let mut result = String::new();
        if let Some(prefix) = &self.prefix {
            result.push_str(prefix);
        }
        result.push_str(&self.number);
        if !self.parts.is_empty() {
            let separator: String = match &self.original_separator {
                Some(separator) => separator.clone(),
                None => {
                    let first_part_long = self
                        .parts
                        .first()
                        .is_some_and(|part| part.chars().count() > 3);
                    if self.prefix.as_deref() == Some("P")
                        || (self.prefix.is_none() && first_part_long)
                    {
                        "-".to_string()
                    } else if self.prefix.is_some() && self.prefix.as_deref() != Some("P") {
                        ".".to_string()
                    } else if self.prefix.is_none() && self.number.chars().count() >= 5 {
                        "-".to_string()
                    } else {
                        ".".to_string()
                    }
                }
            };
            for (idx, part) in self.parts.iter().enumerate() {
                let sep = match (per_part, &self.original_separators) {
                    (true, Some(separators)) => separators
                        .get(idx)
                        .filter(|s| !s.is_empty())
                        .map(String::as_str)
                        .unwrap_or(separator.as_str()),
                    _ => separator.as_str(),
                };
                result.push_str(sep);
                result.push_str(part);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::IeeeCode;

    #[test]
    fn splits_prefix_number_and_dotted_parts() {
        let code = IeeeCode::parse("C135.14").expect("parse");
        assert_eq!(code.prefix.as_deref(), Some("C"));
        assert_eq!(code.number, "135");
        assert_eq!(code.parts, vec!["14".to_string()]);
        assert_eq!(code.original_separator.as_deref(), Some("."));
        assert_eq!(code.render(), "C135.14");
        assert_eq!(code.canonical_render(), "C135.14");
    }

    #[test]
    fn keeps_mixed_per_part_separators_on_the_printed_face() {
        let mixed = IeeeCode::parse("7.4-3-2").expect("parse");
        assert_eq!(mixed.number, "7");
        assert_eq!(mixed.parts, vec!["4", "3", "2"]);
        assert_eq!(mixed.render(), "7.4-3-2");
        assert_eq!(mixed.canonical_render(), "7.4.3.2");
    }

    #[test]
    fn empty_code_does_not_split() {
        assert!(IeeeCode::parse("").is_none());
    }
}
