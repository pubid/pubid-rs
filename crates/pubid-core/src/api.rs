//! The api flavor: API MPMS / typed / typeless identifiers.
//!
//! The artifact binds the captures flat (`type`, `chapter`, `section`,
//! `subsection`, `year`, `number`, `part`, and the combined form's
//! `second_*` fields); the flavor layer reproduces the Ruby builder's
//! cast: `chapter` feeds the MPMS `number`, `type` is dispatch-only
//! (the `_type` tag pins the class), and the slash-combined form drops
//! its type and overwrites number/part/year with the second side's
//! captures (the tree backend's overwrite order, per
//! `Pubid::Api::Builder`). The pre-parse "API MPMP" typo normalization
//! is ingestion-side, exactly like `Pubid::Api::Parser.normalize_input`.

use serde_json::Value;

use crate::artifact::api_artifact;
use crate::bound::{bound_str, optional_bound_str, optional_hash_str};
use crate::error::Result;

/// What concrete API class an identifier belongs to (the `_type` tag
/// and the human type token together).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKind {
    Bulletin,
    ContinuousOperationsStandard,
    Mpms,
    Publication,
    RecommendedPractice,
    Specification,
    Standard,
    TechnicalReport,
    TypelessStandard,
}

use ApiKind::*;

impl ApiKind {
    /// The shared `_type` prefix every api tag carries (the enum's
    /// dispatch arm in the conformance router matches on it).
    pub const KIND_PREFIX: &'static str = "pubid:api:";

    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            Bulletin => "pubid:api:bulletin",
            ContinuousOperationsStandard => "pubid:api:continuous-operations-standard",
            Mpms => "pubid:api:mpms",
            Publication => "pubid:api:publication",
            RecommendedPractice => "pubid:api:recommended-practice",
            Specification => "pubid:api:specification",
            Standard => "pubid:api:standard",
            TechnicalReport => "pubid:api:technical-report",
            TypelessStandard => "pubid:api:typeless-standard",
        }
    }

    /// The human type token (the `type_string` on the Ruby leaf; the
    /// typeless class renders none).
    fn type_string(self) -> Option<&'static str> {
        match self {
            Bulletin => Some("BULL"),
            ContinuousOperationsStandard => Some("COS"),
            Mpms => Some("MPMS"),
            Publication => Some("PUBL"),
            RecommendedPractice => Some("RP"),
            Specification => Some("SPEC"),
            Standard => Some("STD"),
            TechnicalReport => Some("TR"),
            TypelessStandard => None,
        }
    }

    fn from_type_tag(tag: &str) -> Option<Self> {
        [
            Bulletin,
            ContinuousOperationsStandard,
            Mpms,
            Publication,
            RecommendedPractice,
            Specification,
            Standard,
            TechnicalReport,
            TypelessStandard,
        ]
        .into_iter()
        .find(|kind| kind.type_tag() == tag)
    }

    /// The parse-tree `type` token -> class (`Pubid::Api::Builder::
    /// TYPE_CLASS_MAP`). The token selects the class in either face the
    /// catalogue prints it ("API STD 650", "API Std 650"): the Ruby builder
    /// upcases the token before the lookup, so the two spellings of one type
    /// stay one document.
    fn from_type_token(token: &str) -> Option<Self> {
        match token.to_ascii_uppercase().as_str() {
            "BULL" => Some(Bulletin),
            "MPMS" => Some(Mpms),
            "RP" | "RECOMMENDED PRACTICE" => Some(RecommendedPractice),
            "SPEC" => Some(Specification),
            "STD" => Some(Standard),
            "TR" => Some(TechnicalReport),
            "COS" => Some(ContinuousOperationsStandard),
            "PUBL" => Some(Publication),
            _ => None,
        }
    }
}

/// The api identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiIdentifier {
    /// The concrete class (drives `_type` and the human type token).
    pub kind: ApiKind,
    /// The document number; for MPMS this is the CHAPTER (the builder
    /// routes `chapter` into `number`).
    pub number: String,
    /// The `, Part N` suffix.
    pub part: Option<String>,
    /// The MPMS chapter section (after the first dot).
    pub section: Option<String>,
    /// The MPMS chapter subsection (after the second dot).
    pub subsection: Option<String>,
    /// The `-YYYY` / `:YYYY` date year.
    pub year: Option<String>,
    /// A supplemental edition tail ("+ADDENDUM 1:2026", "ADDENDUM 1
    /// (11/26)"): another document of the same standard, so identity
    /// (pubid#947).
    pub addendum: Option<String>,
    /// An errata tail ("ERRATA 1 (08/2026)", "Errata 4 (10/2026)").
    pub errata: Option<String>,
}

impl ApiIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact (the MPMP typo
    /// normalizes to MPMS first, exactly like the Ruby ingestion).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = api_artifact()?;
        let normalized = if input.contains("API MPMP") {
            input.replace("API MPMP", "API MPMS")
        } else {
            input.to_string()
        };
        // The catalogue's `API STD 6AV1:` prints the year separator with no
        // year after it (relaton-data-bsi#2, pubid-grammar#226): a curated
        // exact-id exception, so other trailing colons stay invalid.
        let normalized = if normalized == "API STD 6AV1:" {
            "API STD 6AV1".to_string()
        } else {
            normalized
        };
        let bound = artifact.parse_and_bind(Self::ENTRY, &normalized)?;

        // The combined form: drop the type dispatch and overwrite the
        // first side's number/part/year with the second side's (the
        // builder's unflatten_combined; a combined form always builds
        // the typeless class). A slot the second side does not carry
        // keeps the FIRST side's value — `API COS 1-07/RP 75, 4th edition`
        // has no second part, so its `part` stays "07" ("API 75-07").
        let (kind, number, part, year) = if optional_bound_str(&bound, "second_number").is_some()
            || optional_bound_str(&bound, "second_type").is_some()
        {
            (
                TypelessStandard,
                bound_str(&bound, "second_number")?.to_string(),
                optional_bound_str(&bound, "second_part")
                    .or_else(|| optional_bound_str(&bound, "part"))
                    .map(str::to_string),
                optional_bound_str(&bound, "second_year")
                    .or_else(|| optional_bound_str(&bound, "year"))
                    .map(str::to_string),
            )
        } else if let Some(chapter) = optional_bound_str(&bound, "chapter") {
            // MPMS: the chapter IS the document number.
            (
                Mpms,
                chapter.to_string(),
                None,
                optional_bound_str(&bound, "year").map(str::to_string),
            )
        } else {
            let kind = optional_bound_str(&bound, "type")
                .and_then(ApiKind::from_type_token)
                .unwrap_or(TypelessStandard);
            (
                kind,
                bound_str(&bound, "number")?.to_string(),
                optional_bound_str(&bound, "part").map(str::to_string),
                optional_bound_str(&bound, "year").map(str::to_string),
            )
        };

        Ok(Self {
            kind,
            number,
            part,
            section: optional_bound_str(&bound, "section").map(str::to_string),
            subsection: optional_bound_str(&bound, "subsection").map(str::to_string),
            year,
            addendum: optional_bound_str(&bound, "addendum").map(str::to_string),
            errata: optional_bound_str(&bound, "errata").map(str::to_string),
        })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(ApiKind::from_type_tag)
            .ok_or_else(|| crate::error::Error::InvalidHash {
                detail: format!("unknown api _type {:?}", hash.get("_type")),
            })?;
        Ok(Self {
            kind,
            number: crate::bound::hash_str(hash, "number")?.to_string(),
            part: optional_hash_str(hash, "part").map(str::to_string),
            section: optional_hash_str(hash, "section").map(str::to_string),
            subsection: optional_hash_str(hash, "subsection").map(str::to_string),
            year: optional_hash_str(hash, "year").map(str::to_string),
            addendum: optional_hash_str(hash, "addendum").map(str::to_string),
            errata: optional_hash_str(hash, "errata").map(str::to_string),
        })
    }

    /// The canonical hash: `_type` first, then the attributes (absent
    /// optionals are omitted; the type token never serializes).
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        object.insert("number".into(), self.number.clone().into());
        for (name, value) in [
            ("part", &self.part),
            ("section", &self.section),
            ("subsection", &self.subsection),
            ("year", &self.year),
            ("addendum", &self.addendum),
            ("errata", &self.errata),
        ] {
            if let Some(value) = value {
                object.insert(name.into(), value.clone().into());
            }
        }
        Value::Object(object)
    }

    /// The canonical human representation (three render shapes, per
    /// `Pubid::Api::Renderer`).
    pub fn to_human(&self) -> String {
        let code = match &self.part {
            Some(part) => format!("{}-{}", self.number, part),
            None => self.number.clone(),
        };
        match self.kind {
            Mpms => {
                let mut parts = vec![
                    "API".to_string(),
                    "MPMS".to_string(),
                    format!("CH {}", self.number),
                ];
                if let Some(section) = &self.section {
                    parts.push(format!(".{section}"));
                    if let Some(subsection) = &self.subsection {
                        parts.push(format!(".{subsection}"));
                    }
                }
                // The Ruby renderer joins with a space then closes
                // " ." -> "." so the section hangs off the chapter.
                let mut result = parts.join(" ").replace(" .", ".");
                // The year joins the designation with no space ("API MPMS
                // CH 11.3.3.2-1974"): riding the " "-joined array printed
                // "… 11.3.3.2 -1974", a string the grammar cannot read
                // back (pubid#937's stray space).
                if let Some(year) = &self.year {
                    result.push_str(&format!("-{year}"));
                }
                result.push_str(&self.product_tail());
                result
            }
            TypelessStandard => {
                // Same no-space year join as the MPMS shape ("API
                // 510-2014").
                let mut result = ["API".to_string(), code].join(" ");
                if let Some(year) = &self.year {
                    result.push_str(&format!("-{year}"));
                }
                result.push_str(&self.product_tail());
                result
            }
            kind => {
                let mut parts = vec!["API".to_string()];
                if let Some(token) = kind.type_string() {
                    parts.push(token.to_string());
                }
                parts.push(code);
                // Same no-space year join as the MPMS shape ("API STD
                // 650-2020").
                let mut result = parts.join(" ");
                if let Some(year) = &self.year {
                    result.push_str(&format!("-{year}"));
                }
                result.push_str(&self.product_tail());
                result
            }
        }
    }

    /// `Renderer#product_tail`: the addendum and the errata print after the
    /// date, in that order, each as its own space-joined word.
    fn product_tail(&self) -> String {
        let mut tail = String::new();
        if let Some(addendum) = &self.addendum {
            tail.push_str(&format!(" {addendum}"));
        }
        if let Some(errata) = &self.errata {
            tail.push_str(&format!(" {errata}"));
        }
        tail
    }

    /// The URN: `urn:api:std:<number>[:-<part>][:<year>]` (the base
    /// generator's segments with the `urn_part` leading dash).
    pub fn to_urn(&self) -> String {
        let mut urn = format!("urn:api:std:{}", self.number);
        if let Some(part) = &self.part {
            urn.push_str(&format!(":-{part}"));
        }
        if let Some(year) = &self.year {
            urn.push_str(&format!(":{year}"));
        }
        urn
    }
}

#[cfg(test)]
mod tests {
    use super::ApiIdentifier;
    use serde_json::json;

    #[test]
    fn mpms_routes_chapter_into_number_and_glues_sections() {
        let id = ApiIdentifier::parse("API MPMS CH 11.2.5").expect("parse");
        assert_eq!(id.kind, super::ApiKind::Mpms);
        assert_eq!(id.number, "11");
        assert_eq!(id.section.as_deref(), Some("2"));
        assert_eq!(id.subsection.as_deref(), Some("5"));
        assert_eq!(id.to_human(), "API MPMS CH 11.2.5");
        assert_eq!(id.to_urn(), "urn:api:std:11");
        assert_eq!(
            id.to_hash(),
            json!({
                "_type": "pubid:api:mpms",
                "number": "11",
                "section": "2",
                "subsection": "5",
            })
        );
    }

    #[test]
    fn typed_identifier_carries_the_type_token_and_part() {
        let id = ApiIdentifier::parse("API RP 100-3").expect("parse");
        assert_eq!(id.kind, super::ApiKind::RecommendedPractice);
        assert_eq!(id.number, "100");
        assert_eq!(id.part.as_deref(), Some("3"));
        assert_eq!(id.to_human(), "API RP 100-3");
        assert_eq!(id.to_urn(), "urn:api:std:100:-3");
    }

    #[test]
    fn typeless_renders_without_the_type_token() {
        let id = ApiIdentifier::parse("API 5L").expect("parse");
        assert_eq!(id.kind, super::ApiKind::TypelessStandard);
        assert_eq!(id.to_human(), "API 5L");
    }

    #[test]
    fn the_mpmp_typo_normalizes_to_mpms_before_parsing() {
        let id = ApiIdentifier::parse("API MPMP CH 10.10").expect("parse");
        assert_eq!(id.to_human(), "API MPMS CH 10.10");
        assert_eq!(id.to_urn(), "urn:api:std:10");
    }

    #[test]
    fn the_year_joins_the_designation_with_no_space() {
        // pubid#937's stray space: the year used to ride the " "-joined
        // array, printing "API MPMS CH 11.1 -2013" — a string the grammar
        // cannot read back.
        let mpms = ApiIdentifier::parse("API MPMS Ch. 11.1:2013").expect("parse");
        assert_eq!(mpms.to_human(), "API MPMS CH 11.1-2013");
        let bulletin = ApiIdentifier::parse("API Bull 75L:2007").expect("parse");
        assert_eq!(bulletin.to_human(), "API BULL 75L-2007");
        let typeless = ApiIdentifier::parse("API 510:2014").expect("parse");
        assert_eq!(typeless.to_human(), "API 510-2014");
    }

    #[test]
    fn the_addendum_and_errata_tails_are_identity() {
        // The two tails API's catalogue prints after a date (pubid#947):
        // each names a different document, so each serializes and renders.
        let errata = ApiIdentifier::parse("API Spec 17J ERRATA 1 (08/2026)").expect("parse");
        assert_eq!(errata.errata.as_deref(), Some("ERRATA 1 (08/2026)"));
        assert_eq!(
            errata.to_hash(),
            json!({"_type": "pubid:api:specification", "number": "17J",
                   "errata": "ERRATA 1 (08/2026)"})
        );
        assert_eq!(errata.to_human(), "API SPEC 17J ERRATA 1 (08/2026)");

        let addendum = ApiIdentifier::parse("API SPEC 17J-2024 +ADDENDUM 1:2026").expect("parse");
        assert_eq!(addendum.addendum.as_deref(), Some("+ADDENDUM 1:2026"));
        assert_eq!(addendum.part.as_deref(), Some("2024"));
        assert_eq!(addendum.to_human(), "API SPEC 17J-2024 +ADDENDUM 1:2026");
        assert_eq!(addendum.to_urn(), "urn:api:std:17J:-2024");
        // The storefront's colon spelling of the same document renders onto
        // the canonical human (the alias lane of the corpus row).
        let alias = ApiIdentifier::parse("API SPEC 17J:2024+ADDENDUM 1:2026").expect("parse alias");
        assert_eq!(alias.to_human(), "API SPEC 17J-2024 +ADDENDUM 1:2026");
    }

    #[test]
    fn a_combined_form_keeps_the_first_side_part() {
        // The second side of a slash-combined reference carries no part
        // here, so the first side's "07" survives the overwrite
        // (Builder#unflatten_combined).
        let combined = ApiIdentifier::parse("API COS 1-07/RP 75, 4th edition").expect("parse");
        assert_eq!(combined.kind, super::ApiKind::TypelessStandard);
        assert_eq!(
            combined.to_hash(),
            json!({"_type": "pubid:api:typeless-standard", "number": "75", "part": "07"})
        );
        assert_eq!(combined.to_human(), "API 75-07");
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = ApiIdentifier::parse("API COS 1-08").expect("parse");
        let rebuilt = ApiIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(rebuilt.to_human(), "API COS 1-08");
    }

    #[test]
    fn the_catalogue_trailing_colon_exception_is_exact() {
        let id = crate::api::ApiIdentifier::parse("API STD 6AV1:").expect("parse");
        assert_eq!(id.to_human(), "API STD 6AV1");
        assert!(crate::api::ApiIdentifier::parse("API MPMS CH.11.3.3.2:").is_err());
    }
}
