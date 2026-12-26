//! The `doi_pfs` flavor: the PFS-compiled twin of [`crate::doi`].
//!
//! This is a **compiled** flavor, not a hand-written one: its grammar is
//! pubid-grammar's `definitions/doi.pfs` compiled into the vendored
//! `artifacts/doi_pfs.json` envelope. It registers beside the coded
//! `doi` flavor so the compiled pipeline is proven against the coded one
//! without cutover — the twin is a parity alias, not a second scheme.
//!
//! # Why the twin reuses the coded identifier
//!
//! The definition declares the SCHEME's canonical wire tag
//! (`pubid:doi:resource`) and the scheme's URN namespace (`doi`), so the
//! twin's `to_hash`, human and URN are byte-identical with the coded
//! flavor's. One scheme, one `_type`, one global resolution: the parse
//! entry therefore returns the coded [`DoiIdentifier`] through the fleet
//! [`Identifier`], and the flavor adds no model of its own. Only the
//! bound wire map differs — the coded grammar captures the registrar
//! digits after its literal `10.` (its builder re-adds the prefix), while
//! the compiled pattern captures the whole `10.` face, so this flavor
//! binds `prefix` directly.
//!
//! # Routing
//!
//! The twin claims the same prefixes as the coded flavor, so detection
//! keeps resolving `doi:`-faced strings to `doi` (the gem's registry
//! sorts the coded key first; here the crate's leading-token vote names
//! `doi` the owner and this flavor carries no arm). The twin is reached
//! through its own flavor name.

use crate::artifact::doi_pfs_artifact;
use crate::bound::bound_str;
use crate::conformance::Identifier;
use crate::doi::DoiIdentifier;
use crate::error::Result;

/// The doi_pfs flavor's parse entry.
///
/// Parses through the compiled envelope and returns the coded doi
/// identifier (the scheme's single identity: the twin's hash, human and
/// URN are the coded flavor's own).
pub fn parse_entry(input: &str) -> Result<Identifier> {
    let artifact = doi_pfs_artifact()?;
    let bound = artifact.parse_and_bind(DoiIdentifier::ENTRY, input)?;
    Ok(Identifier::Doi(DoiIdentifier {
        // The compiled pattern captures the whole `10.` face — no cast.
        prefix: bound_str(&bound, "prefix")?.to_string(),
        suffix: bound_str(&bound, "suffix")?.to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::flavor_impl;

    /// The canonical humans and the alias spellings parse to the coded
    /// doi identity (the compiled pattern binds the whole `10.` face).
    #[test]
    fn parses_the_printed_faces_to_the_coded_identity() {
        for input in [
            "doi:10.1000/182",
            "10.1006/jmbi.1998.2354",
            "DOI:10.6028/NIST.2022-04-15.001",
            "https://doi.org/10.1000/182",
        ] {
            let identifier = parse_entry(input).unwrap_or_else(|err| panic!("{input}: {err}"));
            assert_eq!(
                identifier,
                Identifier::Doi(DoiIdentifier::parse(input).unwrap())
            );
        }
    }

    /// The twin is a parity alias: hash, human and URN are the coded
    /// flavor's own bytes.
    #[test]
    fn the_identity_surfaces_are_the_coded_flavors() {
        let twin = parse_entry("doi:10.1000/182").unwrap();
        assert_eq!(
            twin.to_hash(),
            serde_json::json!({
                "_type": "pubid:doi:resource",
                "prefix": "10.1000",
                "suffix": "182",
            })
        );
        assert_eq!(twin.to_human(), "doi:10.1000/182");
        assert_eq!(twin.to_urn().as_deref(), Some("urn:doi"));
    }

    /// The scheme's malformed inputs are rejected, exactly as the coded
    /// flavor rejects them.
    #[test]
    fn rejects_the_malformed_faces() {
        for input in ["doi:", "doi:10", "doi:10.X/abc", "doi:10.1000/", "nonsense"] {
            assert!(parse_entry(input).is_err(), "{input} unexpectedly parsed");
        }
    }

    /// The flavor is registered under its own name, and detection keeps
    /// resolving the `doi:` face to the coded flavor.
    #[test]
    fn the_flavor_is_wired_and_detection_stays_with_the_coded_flavor() {
        assert_eq!(flavor_impl("doi_pfs").unwrap().name(), "doi_pfs");
        let (flavor, _) = crate::resolver::detect_identifier("doi:10.1000/182").unwrap();
        assert_eq!(flavor, "doi");
    }
}
