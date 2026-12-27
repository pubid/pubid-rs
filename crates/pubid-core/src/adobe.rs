//! The adobe flavor: Adobe technical notes (`Adobe TN 5014`, the legacy
//! `Adobe Technical Note #5014`, `ATN5014` and the bare number) and the
//! slug-keyed named publications (`adobe-glyph-list`, `adobe-japan1-7`
//! with its version split off).
//!
//! The artifact binds one flat map: the `tech_note` wrapper (number and
//! optional filename slug), the bare `tech_note_bare` number, the
//! `publication_version` wrapper (slug and dotted version) and the bare
//! `slug` — the same dispatch `Pubid::Adobe::Builder#build` runs. The
//! canonical renders are `Adobe TN <number>` and
//! `Adobe Publication <slug>[-<version>]`; the URNs are
//! `urn:adobe:tech-note:<number>` and
//! `urn:adobe:publication:<slug>[:v<version>]`.

use serde_json::Value;

use crate::artifact::adobe_artifact;
use crate::bound::{capture_in, hash_str, optional_at, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every adobe tag carries.
pub const KIND_PREFIX: &str = "pubid:adobe:";

/// What concrete adobe class an identifier belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdobeKind {
    /// The numbered technical note (`pubid:adobe:tech-note`).
    TechNote,
    /// The slug-keyed named publication (`pubid:adobe:publication`).
    Publication,
}

impl AdobeKind {
    /// The polymorphic type tag carried in the canonical hash.
    pub fn type_tag(self) -> &'static str {
        match self {
            AdobeKind::TechNote => "pubid:adobe:tech-note",
            AdobeKind::Publication => "pubid:adobe:publication",
        }
    }

    fn from_type_tag(tag: &str) -> Option<Self> {
        [AdobeKind::TechNote, AdobeKind::Publication]
            .into_iter()
            .find(|kind| kind.type_tag() == tag)
    }
}

/// An Adobe identifier: a technical note or a named publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdobeIdentifier {
    /// The concrete class (drives `_type` and the render shape).
    pub kind: AdobeKind,
    /// The technical note number (`5014`) — `None` on a publication.
    pub number: Option<String>,
    /// The filename slug of a technical note (`CIDFont_Spec`), or the
    /// publication's slug (`adobe-glyph-list`).
    pub slug: Option<String>,
    /// The publication's version (`7`, `1.7`) — `None` when unversioned.
    pub version: Option<String>,
}

impl AdobeIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact (`Builder#build`
    /// dispatch order: the tech-note wrapper, the bare number, the
    /// publication-version wrapper, the bare slug).
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = adobe_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        if let Some(tech_note) = bound.get("tech_note").filter(|node| node.is_object()) {
            let number = capture_in(tech_note, "number")
                .ok_or(Error::MissingAttribute { capture: "number" })?;
            return Ok(Self {
                kind: AdobeKind::TechNote,
                number: Some(number.to_string()),
                slug: capture_in(tech_note, "slug").map(str::to_string),
                version: None,
            });
        }
        if let Some(number) = optional_at(&bound, "tech_note_bare") {
            return Ok(Self {
                kind: AdobeKind::TechNote,
                number: Some(number.to_string()),
                slug: None,
                version: None,
            });
        }
        if let Some(publication) = bound
            .get("publication_version")
            .filter(|node| node.is_object())
        {
            let slug = capture_in(publication, "slug")
                .ok_or(Error::MissingAttribute { capture: "slug" })?;
            return Ok(Self {
                kind: AdobeKind::Publication,
                number: None,
                slug: Some(slug.to_string()),
                version: capture_in(publication, "version").map(str::to_string),
            });
        }
        if let Some(slug) = optional_at(&bound, "slug") {
            return Ok(Self {
                kind: AdobeKind::Publication,
                number: None,
                slug: Some(slug.to_string()),
                version: None,
            });
        }
        Err(Error::MissingAttribute { capture: "number" })
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .and_then(AdobeKind::from_type_tag)
            .ok_or_else(|| Error::InvalidHash {
                detail: format!("unknown adobe _type {:?}", hash.get("_type")),
            })?;
        let read = |field: &'static str| optional_hash_str(hash, field).map(str::to_string);
        match kind {
            AdobeKind::TechNote => Ok(Self {
                kind,
                number: Some(hash_str(hash, "number")?.to_string()),
                slug: read("slug"),
                version: None,
            }),
            AdobeKind::Publication => Ok(Self {
                kind,
                number: None,
                slug: Some(hash_str(hash, "slug")?.to_string()),
                version: read("version"),
            }),
        }
    }

    /// The canonical hash: `_type` first, then the class's attributes
    /// (absent optionals are omitted).
    pub fn to_hash(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(slug) = &self.slug {
            object.insert("slug".into(), slug.clone().into());
        }
        if let Some(version) = &self.version {
            object.insert("version".into(), version.clone().into());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Adobe::Renderer`):
    /// `Adobe TN <number>` for a technical note,
    /// `Adobe Publication <slug>[-<version>]` for a publication.
    pub fn to_human(&self) -> String {
        match self.kind {
            AdobeKind::TechNote => {
                format!("Adobe TN {}", self.number.as_deref().unwrap_or_default())
            }
            AdobeKind::Publication => {
                let mut result = format!(
                    "Adobe Publication {}",
                    self.slug.as_deref().unwrap_or_default()
                );
                if let Some(version) = &self.version {
                    result.push('-');
                    result.push_str(version);
                }
                result
            }
        }
    }

    /// The URN (`Pubid::Adobe::UrnGenerator`):
    /// `urn:adobe:tech-note:<number>` or
    /// `urn:adobe:publication:<slug>[:v<version>]`.
    pub fn to_urn(&self) -> String {
        match self.kind {
            AdobeKind::TechNote => format!(
                "urn:adobe:tech-note:{}",
                self.number.as_deref().unwrap_or_default()
            ),
            AdobeKind::Publication => {
                let mut parts = vec![
                    "urn".to_string(),
                    "adobe".to_string(),
                    "publication".to_string(),
                    self.slug.clone().unwrap_or_default(),
                ];
                if let Some(version) = &self.version {
                    parts.push(format!("v{version}"));
                }
                parts.join(":")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AdobeIdentifier, AdobeKind};

    #[test]
    fn tech_note_faces_share_one_identity() {
        for input in ["Adobe TN 12", "Adobe Technical Note #12", "ATN 12"] {
            let id = AdobeIdentifier::parse(input).expect("parse");
            assert_eq!(id.kind, AdobeKind::TechNote);
            assert_eq!(id.number.as_deref(), Some("12"));
            assert_eq!(id.to_human(), "Adobe TN 12");
            assert_eq!(id.to_urn(), "urn:adobe:tech-note:12");
        }
    }

    #[test]
    fn publication_slug_and_version() {
        let id = AdobeIdentifier::parse("adobe-japan1-7").expect("parse");
        assert_eq!(id.kind, AdobeKind::Publication);
        assert_eq!(id.slug.as_deref(), Some("adobe-japan1"));
        assert_eq!(id.version.as_deref(), Some("7"));
        assert_eq!(id.to_human(), "Adobe Publication adobe-japan1-7");
        assert_eq!(id.to_urn(), "urn:adobe:publication:adobe-japan1:v7");
    }

    #[test]
    fn round_trips_through_the_hash() {
        let id = AdobeIdentifier::parse("Adobe TN 5014").expect("parse");
        let rebuilt = AdobeIdentifier::from_hash(&id.to_hash()).expect("from_hash");
        assert_eq!(rebuilt, id);
        assert_eq!(
            id.to_hash(),
            serde_json::json!({ "_type": "pubid:adobe:tech-note", "number": "5014" })
        );
    }
}
