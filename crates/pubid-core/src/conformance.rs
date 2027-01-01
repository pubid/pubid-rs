//! The conformance checker: parse → render → compare over the
//! pubid-testsuite corpus.
//!
//! Mirrors `Pubid::Conformance::Runner` (Ruby) and pubid-ts
//! `src/conformance/`: one corpus case yields a mismatch list (empty
//! means passing — control flow never depends on exception mechanics),
//! review/quarantined rows are counted and skipped, error rows must be
//! rejected, and only a clean flavor's failures gate the verdict.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use serde_json::Value;
use yaml_rust2::{Yaml, YamlLoader};

use crate::amca::AmcaKind;
use crate::api::ApiKind;
use crate::ccsds::CcsdsKind;
use crate::cen_cenelec::CenKind;
use crate::doi::DoiIdentifier;
use crate::ecma::EcmaKind;
use crate::error::{Error, Result};
use crate::etsi::EtsiKind;
use crate::eu::EuKind;
use crate::evs::EvsKind;
use crate::gb::GbKind;
use crate::gost::GostKind;
use crate::jis::JisKind;
use crate::nesc::NescKind;
use crate::plateau::PlateauKind;
pub use crate::wmo::WmoKind;
pub use crate::{
    AmcaIdentifier, AnsiIdentifier, ApiIdentifier, ArxivIdentifier, AsmeIdentifier, AstmIdentifier,
    CalconnectIdentifier, CcsdsIdentifier, CenIdentifier, EcmaIdentifier, EtsiIdentifier,
    EuIdentifier, EvsIdentifier, GbIdentifier, GostIdentifier, IanaIdentifier, IeeeIdentifier,
    IetfIdentifier, IreIdentifier, IsbnIdentifier, JisIdentifier, NescIdentifier, OasisIdentifier,
    OgcIdentifier, PlateauIdentifier, UnIdentifier, W3cIdentifier, WmoIdentifier, XsfIdentifier,
};

// ---------------------------------------------------------------------------
// Identifiers and flavors
// ---------------------------------------------------------------------------

/// A parsed identifier of any ported flavor.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
// The cen_cenelec struct is an order of magnitude larger than the
// small render-layer identifiers; it stays inline because the uniform
// flavor parse wraps every variant the same way.
#[allow(clippy::large_enum_variant)]
pub enum Identifier {
    /// A DOI identifier.
    Doi(DoiIdentifier),
    /// An ISBN (book) identifier.
    Isbn(IsbnIdentifier),
    /// An IANA registry identifier.
    Iana(IanaIdentifier),
    /// An OASIS standard identifier.
    Oasis(OasisIdentifier),
    /// An XSF XEP identifier.
    Xsf(XsfIdentifier),
    /// A UN document identifier.
    Un(UnIdentifier),
    /// An OGC document identifier.
    Ogc(OgcIdentifier),
    /// An IETF identifier (RFC / BCP / STD / FYI / Internet-Draft).
    Ietf(IetfIdentifier),
    /// A W3C identifier (one kind per maturity level).
    W3c(W3cIdentifier),
    /// An API identifier (MPMS / typed / typeless / combined).
    Api(ApiIdentifier),
    /// An AMCA identifier (standard / publication / interpretation).
    Amca(AmcaIdentifier),
    /// A NESC identifier (the IEEE C2 family).
    Nesc(NescIdentifier),
    /// An IRE identifier (the pre-IEEE radio-engineers series).
    Ire(IreIdentifier),
    /// An ANSI identifier (standards and copublished editions).
    Ansi(AnsiIdentifier),
    /// An ECMA identifier (standard / technical report / memento).
    Ecma(EcmaIdentifier),
    /// A GB identifier (Chinese national standards, all-parts).
    Gb(GbIdentifier),
    /// A GOST identifier (interstate/national/harmonized/identical).
    Gost(GostIdentifier),
    /// A CEN/CENELEC identifier (documents, supplements, consolidated,
    /// adopted). Kept inline — the uniform flavor parse wraps it.
    #[allow(clippy::large_enum_variant)]
    CenCenelec(CenIdentifier),
    /// An EVS identifier (plain Estonian standards and adoptions).
    Evs(EvsIdentifier),
    /// A CCSDS identifier (base documents and corrigenda).
    Ccsds(CcsdsIdentifier),
    /// A PLATEAU identifier (handbooks and technical reports).
    Plateau(PlateauIdentifier),
    /// A JIS identifier (industrial standards, WES, supplements).
    Jis(JisIdentifier),
    /// An ETSI identifier (standards and the /A //C supplements).
    Etsi(EtsiIdentifier),
    /// An EU identifier (regulation / directive / decision).
    Eu(EuIdentifier),
    /// An arXiv identifier (e-prints, new form and old form).
    Arxiv(ArxivIdentifier),
    /// A WMO identifier (WMO-No. publications, S-100 specs, annexes).
    Wmo(WmoIdentifier),
    /// An IHO identifier (the S/P/M/B/C series, the S-158 product
    /// model, renamed from `checks_for` by gem #783). The flavor is
    /// ported; its corpus is gated at the testsuite pin.
    Iho(crate::iho::IhoIdentifier),
    /// An IALA identifier (the typed series, the S-2xx product
    /// specifications and the codeless slug publications).
    Iala(crate::iala::IalaIdentifier),
    /// An IEC identifier (the consolidated-chain surface: the base
    /// documents, the `+AMD+COR` chains, the VAP deliverable wrapper
    /// and the attached supplements).
    Iec(crate::iec::IecIdentifier),
    /// An ISO identifier (the 19-class surface: the document types, the
    /// draft ladder, the supplement chains, the directives documents and
    /// the bundled `+` face).
    Iso(crate::iso::IsoIdentifier),
    /// A NEMA identifier (the single `pubid:nema:standard` leaf).
    Nema(crate::nema::NemaIdentifier),
    /// An AAMI identifier (the single `pubid:aami:standard` leaf).
    Aami(crate::aami::AamiIdentifier),
    /// A UL identifier (the single `pubid:ul:standard` leaf).
    Ul(crate::ul::UlIdentifier),
    /// An IEEE identifier (the 23-class surface: the standards, the
    /// project drafts, the supplements, the multi-designation wrappers,
    /// the joint developments and the AIEE/IRE/NESC historical series).
    Ieee(crate::ieee::IeeeIdentifier),
    /// An ITU identifier (the 17-class surface: the Recommendations, the
    /// Reports, the Resolutions, the Handbooks, the Operational Bulletin,
    /// the Radio Regulations, the Questions, the contributions, the
    /// combined designations, the five supplement types and the annex /
    /// appendix wrappers).
    Itu(crate::itu::ItuIdentifier),
    /// A NIST identifier (the 21-class surface: the series classes, the
    /// supplement wrapper, the editable base, and the dated document).
    Nist(crate::nist::NistIdentifier),
    /// A BSI identifier (the 30-class catalogue surface: the British
    /// Standard series, the aerospace prefixes, the Flex forms, the
    /// adopted norms, the national annex, the supplement/addendum
    /// documents, the bundles, the sets and the consolidated editions).
    Bsi(crate::bsi::BsiIdentifier),
    /// An ASME identifier (the single `pubid:asme:standard` leaf: the
    /// standards, the Boiler and Pressure Vessel Code family, the PTC/TR
    /// numbers, the reaffirmations and the joint publications).
    Asme(crate::asme::AsmeIdentifier),
    /// A JCGM identifier (the five-class surface: the guides, the GUM
    /// series, the numbered meetings, the amendments and the
    /// corrigenda).
    Jcgm(crate::jcgm::JcgmIdentifier),
    /// An OMG identifier (the single `pubid:omg:specification` leaf: the
    /// spec-family acronym, its loose version and its document part).
    Omg(crate::omg::OmgIdentifier),
    /// A SAE identifier (the single `pubid:sae:identifier` class that IS
    /// the document type: the family code, the designation, the revision,
    /// the part, the amendment and the edition date).
    Sae(crate::sae::SaeIdentifier),
    /// An ASTM identifier (the 9-class catalogue surface: the lettered
    /// standards and the ISO/ASTM dual-published series, the research
    /// reports, the manuals, the monographs, the data series, the
    /// technical reports, the adjuncts and the work items in progress).
    Astm(crate::astm::AstmIdentifier),
    /// A 3GPP identifier (the two-class surface: the Technical
    /// Specifications and the Technical Reports, with their suffixes,
    /// hyphen parts, releases and versions). The testsuite directory is
    /// `tgpp`; the `_type` and URN namespaces spell `3gpp`.
    Tgpp(crate::tgpp::TgppIdentifier),
    /// An IDF identifier (the five-class surface: the International
    /// Standards, the Reviewed Methods, the amendments and corrigenda over
    /// their base, and the all-parts wrapper).
    Idf(crate::idf::IdfIdentifier),
    /// A CalConnect identifier (the single `pubid:calconnect:standard`
    /// class: the series, number and flat publication date). The testsuite
    /// directory is `calconnect_pfs`; the `_type` spells the scheme.
    Calconnect(crate::calconnect_pfs::CalconnectIdentifier),
    /// A CSA identifier (the eight-class catalogue surface: the standards,
    /// the SERIES designations, the Canadian Electrical Code, the national
    /// and international adoption wrappers, the packages, the bundles and
    /// the combined designations).
    Csa(crate::csa::CsaIdentifier),
    /// A CIE identifier (the ten-class surface: the standards, the joint /
    /// dual published documents, the identical documents, the conferences
    /// and their proceedings papers, the tutorial bundles, the supplements,
    /// the corrigenda and the comma-list bundles).
    Cie(crate::cie::CieIdentifier),
    /// A BIPM identifier (the six families: the committee documents, the
    /// meetings, the Metrologia journal, the SI Brochure, the mises en
    /// pratique and the Consultative-Committee guides).
    Bipm(crate::bipm::BipmIdentifier),
    /// An EASC identifier (the two interstate classes: the ПМГ rules and the
    /// РМГ recommendations).
    Easc(crate::easc::EascIdentifier),
    /// An ASD-STAN identifier (the six leaf types: the European family
    /// `prEN` / `EN` / `TR`, the S-Series IPS specifications, the
    /// Simplified Technical English specification and the SMS series).
    AsdStan(crate::asd_stan::AsdStanIdentifier),
    /// An AIA identifier (the four leaf types: the NAS part standards, the
    /// `MS` military standards, the association's reports and its
    /// specifications).
    Aia(crate::aia::AiaIdentifier),
    /// An Adobe identifier (the technical notes and the slug-keyed
    /// named publications).
    Adobe(crate::adobe::AdobeIdentifier),
    /// An ASHRAE identifier (the standards and guidelines and their five
    /// supplement leaves).
    Ashrae(crate::ashrae::AshraeIdentifier),
    /// An OIML identifier (the document leaves, the Bulletin, the
    /// certification-system face, the dual-published wrapper and the
    /// supplements).
    Oiml(crate::oiml::OimlIdentifier),
}

impl Identifier {
    /// The canonical hash (`_type`-tagged attribute record).
    pub fn to_hash(&self) -> Value {
        match self {
            Identifier::Doi(id) => id.to_hash(),
            Identifier::Isbn(id) => id.to_hash(),
            Identifier::Iana(id) => id.to_hash(),
            Identifier::Oasis(id) => id.to_hash(),
            Identifier::Xsf(id) => id.to_hash(),
            Identifier::Un(id) => id.to_hash(),
            Identifier::Ogc(id) => id.to_hash(),
            Identifier::Ietf(id) => id.to_hash(),
            Identifier::W3c(id) => id.to_hash(),
            Identifier::Api(id) => id.to_hash(),
            Identifier::Amca(id) => id.to_hash(),
            Identifier::Nesc(id) => id.to_hash(),
            Identifier::Ire(id) => id.to_hash(),
            Identifier::Ansi(id) => id.to_hash(),
            Identifier::Ecma(id) => id.to_hash(),
            Identifier::Gb(id) => id.to_hash(),
            Identifier::Gost(id) => id.to_hash(),
            Identifier::CenCenelec(id) => id.to_hash(),
            Identifier::Evs(id) => id.to_hash(),
            Identifier::Ccsds(id) => id.to_hash(),
            Identifier::Plateau(id) => id.to_hash(),
            Identifier::Jis(id) => id.to_hash(),
            Identifier::Etsi(id) => id.to_hash(),
            Identifier::Eu(id) => id.to_hash(),
            Identifier::Arxiv(id) => id.to_hash(),
            Identifier::Wmo(id) => id.to_hash(),
            Identifier::Iho(id) => id.to_hash(),
            Identifier::Iala(id) => id.to_hash(),
            Identifier::Iec(id) => id.to_hash(),
            Identifier::Iso(id) => id.to_hash(),
            Identifier::Nema(id) => id.to_hash(),
            Identifier::Aami(id) => id.to_hash(),
            Identifier::Ul(id) => id.to_hash(),
            Identifier::Ieee(id) => id.to_hash(),
            Identifier::Itu(id) => id.to_hash(),
            Identifier::Nist(id) => id.to_hash(),
            Identifier::Bsi(id) => id.to_hash(),
            Identifier::Asme(id) => id.to_hash(),
            Identifier::Jcgm(id) => id.to_hash(),
            Identifier::Omg(id) => id.to_hash(),
            Identifier::Sae(id) => id.to_hash(),
            Identifier::Astm(id) => id.to_hash(),
            Identifier::Tgpp(id) => id.to_hash(),
            Identifier::Idf(id) => id.to_hash(),
            Identifier::Calconnect(id) => id.to_hash(),
            Identifier::Csa(id) => id.to_hash(),
            Identifier::Cie(id) => id.to_hash(),
            Identifier::Bipm(id) => id.to_hash(),
            Identifier::Easc(id) => id.to_hash(),
            Identifier::AsdStan(id) => id.to_hash(),
            Identifier::Aia(id) => id.to_hash(),
            Identifier::Adobe(id) => id.to_hash(),
            Identifier::Ashrae(id) => id.to_hash(),
            Identifier::Oiml(id) => id.to_hash(),
        }
    }

    /// The canonical human representation.
    pub fn to_human(&self) -> String {
        match self {
            Identifier::Doi(id) => id.to_human(),
            Identifier::Isbn(id) => id.to_human(),
            Identifier::Iana(id) => id.to_human(),
            Identifier::Oasis(id) => id.to_human(),
            Identifier::Xsf(id) => id.to_human(),
            Identifier::Un(id) => id.to_human(),
            Identifier::Ogc(id) => id.to_human(),
            Identifier::Ietf(id) => id.to_human(),
            Identifier::W3c(id) => id.to_human(),
            Identifier::Api(id) => id.to_human(),
            Identifier::Amca(id) => id.to_human(),
            Identifier::Nesc(id) => id.to_human(),
            Identifier::Ire(id) => id.to_human(),
            Identifier::Ansi(id) => id.to_human(),
            Identifier::Ecma(id) => id.to_human(),
            Identifier::Gb(id) => id.to_human(),
            Identifier::Gost(id) => id.to_human(),
            Identifier::CenCenelec(id) => id.to_human(),
            Identifier::Evs(id) => id.to_human(),
            Identifier::Ccsds(id) => id.to_human(),
            Identifier::Plateau(id) => id.to_human(),
            Identifier::Jis(id) => id.to_human(),
            Identifier::Etsi(id) => id.to_human(),
            Identifier::Eu(id) => id.to_human(),
            Identifier::Arxiv(id) => id.to_human(),
            Identifier::Wmo(id) => id.to_human(),
            Identifier::Iho(id) => id.to_human(),
            Identifier::Iala(id) => id.to_human(),
            Identifier::Iec(id) => id.to_human(),
            Identifier::Iso(id) => id.to_human(),
            Identifier::Nema(id) => id.to_human(),
            Identifier::Aami(id) => id.to_human(),
            Identifier::Ul(id) => id.to_human(),
            Identifier::Ieee(id) => id.to_human(),
            Identifier::Itu(id) => id.to_human(),
            Identifier::Nist(id) => id.to_human(),
            Identifier::Bsi(id) => id.to_human(),
            Identifier::Asme(id) => id.to_human(),
            Identifier::Jcgm(id) => id.to_human(),
            Identifier::Omg(id) => id.to_human(),
            Identifier::Sae(id) => id.to_human(),
            Identifier::Astm(id) => id.to_human(),
            Identifier::Tgpp(id) => id.to_human(),
            Identifier::Idf(id) => id.to_human(),
            Identifier::Calconnect(id) => id.to_human(),
            Identifier::Csa(id) => id.to_human(),
            Identifier::Cie(id) => id.to_human(),
            Identifier::Bipm(id) => id.to_human(),
            Identifier::Easc(id) => id.to_human(),
            Identifier::AsdStan(id) => id.to_human(),
            Identifier::Aia(id) => id.to_human(),
            Identifier::Adobe(id) => id.to_human(),
            Identifier::Ashrae(id) => id.to_human(),
            Identifier::Oiml(id) => id.to_human(),
        }
    }

    /// The emitted URN, when the flavor emits one.
    pub fn to_urn(&self) -> Option<String> {
        match self {
            Identifier::Doi(id) => Some(id.to_urn()),
            Identifier::Isbn(id) => Some(id.to_urn()),
            Identifier::Iana(id) => Some(id.to_urn()),
            Identifier::Oasis(id) => Some(id.to_urn()),
            Identifier::Xsf(id) => Some(id.to_urn()),
            Identifier::Un(id) => Some(id.to_urn()),
            Identifier::Ogc(id) => Some(id.to_urn()),
            Identifier::Ietf(id) => Some(id.to_urn()),
            Identifier::W3c(id) => Some(id.to_urn()),
            Identifier::Api(id) => Some(id.to_urn()),
            Identifier::Amca(id) => Some(id.to_urn()),
            Identifier::Nesc(id) => Some(id.to_urn()),
            Identifier::Ire(id) => Some(id.to_urn()),
            Identifier::Ansi(id) => Some(id.to_urn()),
            Identifier::Ecma(id) => Some(id.to_urn()),
            Identifier::Gb(id) => Some(id.to_urn()),
            Identifier::Gost(id) => Some(id.to_urn()),
            Identifier::CenCenelec(id) => Some(id.to_urn()),
            Identifier::Evs(id) => Some(id.to_urn()),
            Identifier::Ccsds(id) => id.to_urn(),
            Identifier::Plateau(id) => Some(id.to_urn()),
            Identifier::Jis(id) => Some(id.to_urn()),
            Identifier::Etsi(id) => Some(id.to_urn()),
            Identifier::Eu(id) => Some(id.to_urn()),
            Identifier::Arxiv(id) => Some(id.to_urn()),
            Identifier::Wmo(id) => Some(id.to_urn()),
            Identifier::Iho(id) => id.to_urn().ok(),
            Identifier::Iala(id) => id.to_urn(),
            Identifier::Iec(id) => Some(id.to_urn()),
            Identifier::Iso(id) => Some(id.to_urn()),
            Identifier::Nema(id) => Some(id.to_urn()),
            Identifier::Aami(id) => Some(id.to_urn()),
            Identifier::Ul(id) => Some(id.to_urn()),
            Identifier::Ieee(id) => Some(id.to_urn()),
            Identifier::Itu(id) => Some(id.to_urn()),
            Identifier::Nist(id) => Some(id.to_urn()),
            Identifier::Bsi(id) => Some(id.to_urn()),
            Identifier::Asme(id) => Some(id.to_urn()),
            Identifier::Jcgm(id) => Some(id.to_urn()),
            Identifier::Omg(id) => Some(id.to_urn()),
            Identifier::Sae(id) => Some(id.to_urn()),
            Identifier::Astm(id) => Some(id.to_urn()),
            Identifier::Tgpp(id) => Some(id.to_urn()),
            Identifier::Idf(id) => Some(id.to_urn()),
            Identifier::Calconnect(id) => Some(id.to_urn()),
            Identifier::Csa(id) => id.to_urn(),
            Identifier::Cie(id) => Some(id.to_urn()),
            Identifier::Bipm(id) => id.to_urn(),
            Identifier::Easc(id) => Some(id.to_urn()),
            Identifier::AsdStan(id) => Some(id.to_urn()),
            Identifier::Aia(id) => Some(id.to_urn()),
            Identifier::Adobe(id) => Some(id.to_urn()),
            Identifier::Ashrae(id) => Some(id.to_urn()),
            Identifier::Oiml(id) => Some(id.to_urn()),
        }
    }

    /// Build from a canonical hash (the polymorphic `_type` dispatch).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let kind = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        match kind {
            DoiIdentifier::TYPE => Ok(Identifier::Doi(DoiIdentifier::from_hash(hash)?)),
            IsbnIdentifier::TYPE => Ok(Identifier::Isbn(IsbnIdentifier::from_hash(hash)?)),
            IanaIdentifier::TYPE => Ok(Identifier::Iana(IanaIdentifier::from_hash(hash)?)),
            OasisIdentifier::TYPE => Ok(Identifier::Oasis(OasisIdentifier::from_hash(hash)?)),
            XsfIdentifier::TYPE => Ok(Identifier::Xsf(XsfIdentifier::from_hash(hash)?)),
            UnIdentifier::TYPE => Ok(Identifier::Un(UnIdentifier::from_hash(hash)?)),
            OgcIdentifier::TYPE => Ok(Identifier::Ogc(OgcIdentifier::from_hash(hash)?)),
            _ if kind.starts_with("pubid:ietf:") => {
                Ok(Identifier::Ietf(IetfIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with("pubid:w3c:") => {
                Ok(Identifier::W3c(W3cIdentifier::from_hash(hash)?))
            }
            AnsiIdentifier::TYPE => Ok(Identifier::Ansi(AnsiIdentifier::from_hash(hash)?)),
            _ if kind.starts_with(EcmaKind::KIND_PREFIX) => {
                Ok(Identifier::Ecma(EcmaIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(GbKind::KIND_PREFIX) => {
                Ok(Identifier::Gb(GbIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(GostKind::KIND_PREFIX) => {
                Ok(Identifier::Gost(GostIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(CenKind::KIND_PREFIX) => {
                Ok(Identifier::CenCenelec(CenIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(EvsKind::KIND_PREFIX) => {
                Ok(Identifier::Evs(EvsIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(CcsdsKind::KIND_PREFIX) => {
                Ok(Identifier::Ccsds(CcsdsIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(PlateauKind::KIND_PREFIX) => {
                Ok(Identifier::Plateau(PlateauIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(JisKind::KIND_PREFIX) => {
                Ok(Identifier::Jis(JisIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(EtsiKind::KIND_PREFIX) => {
                Ok(Identifier::Etsi(EtsiIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(EuKind::KIND_PREFIX) => {
                Ok(Identifier::Eu(EuIdentifier::from_hash(hash)?))
            }
            ArxivIdentifier::TYPE => Ok(Identifier::Arxiv(ArxivIdentifier::from_hash(hash)?)),
            _ if kind.starts_with(WmoKind::KIND_PREFIX) => {
                Ok(Identifier::Wmo(WmoIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::iho::IhoKind::KIND_PREFIX) => {
                Ok(Identifier::Iho(crate::iho::IhoIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::iala::IalaKind::KIND_PREFIX) => Ok(Identifier::Iala(
                crate::iala::IalaIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with("pubid:iec:") => {
                Ok(Identifier::Iec(crate::iec::IecIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::iso::IsoKind::KIND_PREFIX) => {
                Ok(Identifier::Iso(crate::iso::IsoIdentifier::from_hash(hash)?))
            }
            "pubid:nema:standard" => Ok(Identifier::Nema(crate::nema::NemaIdentifier::from_hash(
                hash,
            )?)),
            "pubid:aami:standard" => Ok(Identifier::Aami(crate::aami::AamiIdentifier::from_hash(
                hash,
            )?)),
            "pubid:ul:standard" => Ok(Identifier::Ul(crate::ul::UlIdentifier::from_hash(hash)?)),
            IreIdentifier::TYPE => Ok(Identifier::Ire(IreIdentifier::from_hash(hash)?)),
            _ if kind.starts_with(ApiKind::KIND_PREFIX) => {
                Ok(Identifier::Api(ApiIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(AmcaKind::KIND_PREFIX) => {
                Ok(Identifier::Amca(AmcaIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(NescKind::KIND_PREFIX) => {
                Ok(Identifier::Nesc(NescIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::ieee::IeeeKind::KIND_PREFIX) => Ok(Identifier::Ieee(
                crate::ieee::IeeeIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::itu::ItuKind::KIND_PREFIX) => {
                Ok(Identifier::Itu(crate::itu::ItuIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with("pubid:nist:") => Ok(Identifier::Nist(
                crate::nist::NistIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::bsi::KIND_PREFIX) => {
                Ok(Identifier::Bsi(crate::bsi::BsiIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::asme::KIND_PREFIX) => Ok(Identifier::Asme(
                crate::asme::AsmeIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::jcgm::KIND_PREFIX) => Ok(Identifier::Jcgm(
                crate::jcgm::JcgmIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::omg::KIND_PREFIX) => {
                Ok(Identifier::Omg(crate::omg::OmgIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::sae::KIND_PREFIX) => {
                Ok(Identifier::Sae(crate::sae::SaeIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::astm::KIND_PREFIX) => Ok(Identifier::Astm(
                crate::astm::AstmIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::tgpp::KIND_PREFIX) => Ok(Identifier::Tgpp(
                crate::tgpp::TgppIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::idf::KIND_PREFIX) => {
                Ok(Identifier::Idf(crate::idf::IdfIdentifier::from_hash(hash)?))
            }
            crate::calconnect_pfs::CalconnectIdentifier::TYPE => Ok(Identifier::Calconnect(
                crate::calconnect_pfs::CalconnectIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::csa::KIND_PREFIX) => {
                Ok(Identifier::Csa(crate::csa::CsaIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::cie::KIND_PREFIX) => {
                Ok(Identifier::Cie(crate::cie::CieIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::bipm::KIND_PREFIX) => Ok(Identifier::Bipm(
                crate::bipm::BipmIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::easc::KIND_PREFIX) => Ok(Identifier::Easc(
                crate::easc::EascIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::asd_stan::KIND_PREFIX) => Ok(Identifier::AsdStan(
                crate::asd_stan::AsdStanIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::aia::KIND_PREFIX) => {
                Ok(Identifier::Aia(crate::aia::AiaIdentifier::from_hash(hash)?))
            }
            _ if kind.starts_with(crate::adobe::KIND_PREFIX) => Ok(Identifier::Adobe(
                crate::adobe::AdobeIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::ashrae::KIND_PREFIX) => Ok(Identifier::Ashrae(
                crate::ashrae::AshraeIdentifier::from_hash(hash)?,
            )),
            _ if kind.starts_with(crate::oiml::KIND_PREFIX) => Ok(Identifier::Oiml(
                crate::oiml::OimlIdentifier::from_hash(hash)?,
            )),
            other => Err(Error::InvalidHash {
                detail: format!("unknown _type {other:?}"),
            }),
        }
    }
}

/// A flavor implementation: parse an input into an [`Identifier`].
pub trait FlavorImpl: Sync {
    /// The flavor name (the testsuite `tests/<name>/` directory).
    fn name(&self) -> &'static str;

    /// Parse an input spelling; `Err` when the input must be rejected.
    ///
    /// The returned identifier is the resolved identity: a non-canonical
    /// spelling (`API Bull 97:2013`, whose raw parse carries a `year`
    /// facet) resolves to the identity its canonical render re-parses to
    /// (`API BULL 97-2013`, `part`), so every spelling of one document
    /// yields one typed record and one URN. See [`canonical_identity`].
    fn parse(&self, input: &str) -> Result<Identifier>;
}

/// Resolve a raw parse to its canonical identity: render the parsed
/// identifier and re-parse that render through the same flavor.
///
/// The corpus evaluates an identifier by its identity — the typed
/// components and URN of the canonical render, not the input spelling's
/// parse facets (the reference engines' probes re-parse the render the
/// same way). A spelling whose raw parse carries alias-only facets
/// (`API Bull 97:2013` binds `year`, its canonical render `API BULL
/// 97-2013` binds `part`) therefore resolves to the canonical identity.
/// The re-parse is skipped when the input already is the canonical
/// render, and when the render does not re-parse the raw parse stands.
pub fn canonical_identity(
    input: &str,
    raw: impl Fn(&str) -> Result<Identifier>,
) -> Result<Identifier> {
    let parsed = raw(input)?;
    let human = parsed.to_human();
    if human == input {
        return Ok(parsed);
    }
    match raw(&human) {
        Ok(resolved) => Ok(resolved),
        Err(_) => Ok(parsed),
    }
}

/// The generated `parse` body: the row's own `entry` (a flavor that
/// hands some inputs to another flavor's parser and returns that flavor's
/// identifier), or the wrapped identifier-type parse.
macro_rules! flavor_parse {
    (entry = $entry:path, $variant:ident, $identifier:ty, $input:ident) => {
        $entry($input)
    };
    ($variant:ident, $identifier:ty, $input:ident) => {
        Ok(Identifier::$variant(<$identifier>::parse($input)?))
    };
}

/// Macro: one `FlavorImpl` struct per flavor, the implemented-flavor
/// table, and the name -> implementation lookup. Adding a flavor means
/// adding its module and one row here.
///
/// A row may name the flavor's own parse entry (`entry = path`): when the
/// reference hands some inputs to another flavor's parser and returns that
/// flavor's identifier (the bsi bare adopted string), the entry is the
/// whole parse, returning the [`Identifier`] itself instead of the
/// wrapped flavor parse.
macro_rules! flavor_impls {
    ($( $name:literal => $struct_name:ident, $variant:ident, $identifier:ty $( , entry = $entry:path )? ),* $(,)?) => {
        $(
            #[doc = concat!("The ", $name, " flavor implementation.")]
            pub struct $struct_name;

            impl FlavorImpl for $struct_name {
                fn name(&self) -> &'static str {
                    $name
                }

                fn parse(&self, input: &str) -> Result<Identifier> {
                    let raw = |input: &str| {
                        flavor_parse!($( entry = $entry, )? $variant, $identifier, input)
                    };
                    canonical_identity(input, raw)
                }
            }
        )*

        /// The implemented flavors, by testsuite name.
        pub fn implemented_flavors() -> BTreeSet<&'static str> {
            BTreeSet::from([ $( $name, )* ])
        }

        /// The flavor implementation for a testsuite name.
        pub fn flavor_impl(name: &str) -> Option<&'static dyn FlavorImpl> {
            match name {
                $( $name => Some(&$struct_name), )*
                _ => None,
            }
        }
    };
}

flavor_impls!(
    "doi" => DoiImpl, Doi, crate::doi::DoiIdentifier,
    "doi_pfs" => DoiPfsImpl, Doi, crate::doi::DoiIdentifier, entry = crate::doi_pfs::parse_entry,
    "cen_pfs" => CenPfsImpl, CenCenelec, CenIdentifier, entry = crate::cen_pfs::parse_entry,
    "calconnect_pfs" => CalconnectPfsImpl, Calconnect, CalconnectIdentifier,
    "bsi_pfs" => BsiPfsImpl, Bsi, crate::bsi::BsiIdentifier, entry = crate::bsi_pfs::parse_entry,
    "etsi_pfs" => EtsiPfsImpl, Etsi, crate::etsi::EtsiIdentifier, entry = crate::etsi_pfs::parse_entry,
    "isbn" => IsbnImpl, Isbn, IsbnIdentifier,
    "iana" => IanaImpl, Iana, IanaIdentifier,
    "oasis" => OasisImpl, Oasis, OasisIdentifier,
    "xsf" => XsfImpl, Xsf, XsfIdentifier,
    "un" => UnImpl, Un, UnIdentifier,
    "ogc" => OgcImpl, Ogc, OgcIdentifier,
    "ietf" => IetfImpl, Ietf, IetfIdentifier,
    "w3c" => W3cImpl, W3c, W3cIdentifier,
    "api" => ApiImpl, Api, ApiIdentifier,
    "amca" => AmcaImpl, Amca, AmcaIdentifier,
    "nesc" => NescImpl, Nesc, NescIdentifier,
    "ire" => IreImpl, Ire, IreIdentifier,
    "ansi" => AnsiImpl, Ansi, AnsiIdentifier,
    "ecma" => EcmaImpl, Ecma, EcmaIdentifier,
    "gb" => GbImpl, Gb, GbIdentifier,
    "gost" => GostImpl, Gost, GostIdentifier,
    "cen_cenelec" => CenCenelecImpl, CenCenelec, CenIdentifier,
    "evs" => EvsImpl, Evs, EvsIdentifier,
    "ccsds" => CcsdsImpl, Ccsds, CcsdsIdentifier,
    "plateau" => PlateauImpl, Plateau, PlateauIdentifier,
    "jis" => JisImpl, Jis, JisIdentifier,
    "etsi" => EtsiImpl, Etsi, EtsiIdentifier,
    "eu" => EuImpl, Eu, EuIdentifier,
    "arxiv" => ArxivImpl, Arxiv, ArxivIdentifier,
    "wmo" => WmoImpl, Wmo, WmoIdentifier,
    "iho" => IhoImpl, Iho, crate::iho::IhoIdentifier,
    "iala" => IalaImpl, Iala, crate::iala::IalaIdentifier,
    "iec" => IecImpl, Iec, crate::iec::IecIdentifier,
    "iso" => IsoImpl, Iso, crate::iso::IsoIdentifier,
    "nema" => NemaImpl, Nema, crate::nema::NemaIdentifier,
    "aami" => AamiImpl, Aami, crate::aami::AamiIdentifier,
    "ul" => UlImpl, Ul, crate::ul::UlIdentifier,
    "ieee" => IeeeImpl, Ieee, crate::ieee::IeeeIdentifier,
    "itu" => ItuImpl, Itu, crate::itu::ItuIdentifier,
    "nist" => NistImpl, Nist, crate::nist::NistIdentifier,
    "bsi" => BsiImpl, Bsi, crate::bsi::BsiIdentifier, entry = crate::bsi::parse_entry,
    "asme" => AsmeImpl, Asme, crate::asme::AsmeIdentifier,
    "jcgm" => JcgmImpl, Jcgm, crate::jcgm::JcgmIdentifier,
    "omg" => OmgImpl, Omg, crate::omg::OmgIdentifier,
    "sae" => SaeImpl, Sae, crate::sae::SaeIdentifier,
    "astm" => AstmImpl, Astm, crate::astm::AstmIdentifier,
    "tgpp" => TgppImpl, Tgpp, crate::tgpp::TgppIdentifier,
    "idf" => IdfImpl, Idf, crate::idf::IdfIdentifier,
    "csa" => CsaImpl, Csa, crate::csa::CsaIdentifier, entry = crate::csa::parse_entry,
    "cie" => CieImpl, Cie, crate::cie::CieIdentifier,
    "bipm" => BipmImpl, Bipm, crate::bipm::BipmIdentifier,
    "easc" => EascImpl, Easc, crate::easc::EascIdentifier,
    "calconnect" => CalconnectImpl, Calconnect, CalconnectIdentifier, entry = crate::calconnect::parse_entry,
    "asd_stan" => AsdStanImpl, AsdStan, crate::asd_stan::AsdStanIdentifier,
    "aia" => AiaImpl, Aia, crate::aia::AiaIdentifier,
    "adobe" => AdobeImpl, Adobe, crate::adobe::AdobeIdentifier,
    "ashrae" => AshraeImpl, Ashrae, crate::ashrae::AshraeIdentifier,
    "oiml" => OimlImpl, Oiml, crate::oiml::OimlIdentifier,
);

// ---------------------------------------------------------------------------
// Corpus wire contract
// ---------------------------------------------------------------------------

/// A non-normalized alias spelling from a corpus row.
#[derive(Debug, Clone)]
pub struct Alias {
    /// The alias spelling to parse.
    pub spelling: String,
    /// Render/parse rounds needed to reach the canonical human (above 1
    /// only, a documented multi-round normalization chain).
    pub rounds: u32,
}

/// One corpus case, per the testsuite wire contract (schema/
/// test.schema.yaml in pubid-testsuite is the authority).
#[derive(Debug, Clone)]
pub struct CorpusCase {
    /// The row id, e.g. `doi.resource.0001`.
    pub id: String,
    /// The reference implementation's canonical hash, carried as data.
    pub identifier: Option<Value>,
    /// The canonical spelling AND canonical parse input.
    pub human: Option<String>,
    /// The emitted URN, absent when the reference emits none.
    pub urn: Option<String>,
    /// The non-normalized alias spellings.
    pub aliases: Vec<Alias>,
    /// The raw input on debt/negative rows.
    pub input: Option<String>,
    /// The row expects an error (`expect.error`).
    pub expect_error: bool,
    /// Reference-bug debt: nothing to gate on.
    pub quarantined: bool,
    /// The rendered human does not re-parse in the reference itself.
    pub render_unreparseable: bool,
    /// Contract-linked expectation flag; never gated.
    pub review: Option<String>,
}

/// The `_status.yaml` gate.
#[derive(Debug, Clone, Copy)]
pub struct Status {
    /// Whether the flavor's ledger is clean.
    pub clean: bool,
    /// The ledger's known mismatch count.
    pub known_mismatches: u64,
}

/// A flavor's corpus: positive rows, negative rows, and the status gate.
#[derive(Debug, Clone)]
pub struct FlavorCorpus {
    /// The flavor name.
    pub flavor: String,
    /// Rows from the positive corpus files.
    pub positives: Vec<CorpusCase>,
    /// Rows from `_negative.yaml`.
    pub negatives: Vec<CorpusCase>,
    /// The `_status.yaml` gate, when present.
    pub status: Option<Status>,
}

impl FlavorCorpus {
    /// Load a flavor's corpus from a testsuite checkout
    /// (`tests_root` is the checkout's `tests/` directory).
    ///
    /// Underscore-prefixed files other than `_negative.yaml` /
    /// `_status.yaml` are exporter metadata (normalization chains,
    /// unparsed-debt notes), not corpus rows; they are skipped here so
    /// a checkout run reads the same rows the vendored slice carries.
    pub fn from_dir(tests_root: &Path, flavor: &str) -> Result<Self> {
        let dir = tests_root.join(flavor);
        let mut entries: Vec<(String, String)> = Vec::new();
        let list = std::fs::read_dir(&dir).map_err(Error::Io)?;
        for entry in list {
            let entry = entry.map_err(Error::Io)?;
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".yaml") {
                continue;
            }
            if name.starts_with('_') && name != "_negative.yaml" && name != "_status.yaml" {
                continue;
            }
            let text = std::fs::read_to_string(entry.path()).map_err(Error::Io)?;
            entries.push((name, text));
        }
        entries.sort();
        Self::from_entries(flavor, &entries)
    }

    /// Build a corpus from named YAML documents (embedded fixture use).
    pub fn from_entries(flavor: &str, entries: &[(String, String)]) -> Result<Self> {
        let mut positives = Vec::new();
        let mut negatives = Vec::new();
        let mut status = None;
        for (name, text) in entries {
            let path = format!("{flavor}/{name}");
            if name == "_status.yaml" {
                status = Some(status_from_yaml(text, &path)?);
            } else if name == "_negative.yaml" {
                negatives = cases_from_yaml(text, &path)?;
            } else {
                positives.extend(cases_from_yaml(text, &path)?);
            }
        }
        Ok(Self {
            flavor: flavor.to_string(),
            positives,
            negatives,
            status,
        })
    }
}

/// The vendored testsuite slices (`fixtures/testsuite/<flavor>/`), one
/// embedded corpus loader per flavor: `vendored_corpus(name)` builds
/// the flavor's corpus from `include_str!`ed files, so `cargo test`
/// needs no network.
macro_rules! vendored_corpora {
    ($( $flavor:literal => [ $( ($file:literal, $const_name:ident) ),* $(,)? ] ),* $(,)?) => {
        $(
            $(
                const $const_name: &str = include_str!(concat!(
                    "../fixtures/testsuite/", $flavor, "/", $file
                ));
            )*
        )*

        /// The vendored corpus for a flavor; `None` when the crate
        /// carries no slice for it.
        pub fn vendored_corpus(flavor: &str) -> Option<Result<FlavorCorpus>> {
            let entries: Vec<(String, String)> = match flavor {
                $(
                    $flavor => vec![ $( ($file.to_string(), $const_name.to_string()) ),* ],
                )*
                _ => return None,
            };
            Some(FlavorCorpus::from_entries(flavor, &entries))
        }

        /// The flavor names with a vendored corpus slice.
        pub const VENDORED_CORPORA: &[&str] = &[ $( $flavor, )* ];
    };
}

vendored_corpora!(
    "doi" => [("resource.yaml", DOI_RESOURCE), ("_negative.yaml", DOI_NEGATIVE), ("_status.yaml", DOI_STATUS)],
    "doi_pfs" => [
        ("resource.yaml", DOI_PFS_RESOURCE), ("_negative.yaml", DOI_PFS_NEGATIVE),
        ("_status.yaml", DOI_PFS_STATUS),
    ],
    "isbn" => [("book.yaml", ISBN_BOOK), ("_negative.yaml", ISBN_NEGATIVE), ("_status.yaml", ISBN_STATUS)],
    "iana" => [("registry.yaml", IANA_REGISTRY), ("_negative.yaml", IANA_NEGATIVE), ("_status.yaml", IANA_STATUS)],
    "oasis" => [("standard.yaml", OASIS_STANDARD), ("_status.yaml", OASIS_STATUS)],
    "xsf" => [("xep.yaml", XSF_XEP), ("_status.yaml", XSF_STATUS)],
    "un" => [("document.yaml", UN_DOCUMENT), ("_negative.yaml", UN_NEGATIVE), ("_status.yaml", UN_STATUS)],
    "ogc" => [("document.yaml", OGC_DOCUMENT), ("_negative.yaml", OGC_NEGATIVE), ("_status.yaml", OGC_STATUS)],
    "ietf" => [
        ("bcp.yaml", IETF_BCP), ("fyi.yaml", IETF_FYI), ("internet_draft.yaml", IETF_INTERNET_DRAFT),
        ("rfc.yaml", IETF_RFC), ("std.yaml", IETF_STD), ("_status.yaml", IETF_STATUS),
    ],
    "w3c" => [
        ("candidate_recommendation.yaml", W3C_CANDIDATE_RECOMMENDATION),
        ("candidate_recommendation_draft.yaml", W3C_CANDIDATE_RECOMMENDATION_DRAFT),
        ("draft_note.yaml", W3C_DRAFT_NOTE),
        ("note.yaml", W3C_NOTE),
        ("obsolete_recommendation.yaml", W3C_OBSOLETE_RECOMMENDATION),
        ("proposed_edited_recommendation.yaml", W3C_PROPOSED_EDITED_RECOMMENDATION),
        ("proposed_recommendation.yaml", W3C_PROPOSED_RECOMMENDATION),
        ("recommendation.yaml", W3C_RECOMMENDATION),
        ("standard.yaml", W3C_STANDARD),
        ("superseded_recommendation.yaml", W3C_SUPERSEDED_RECOMMENDATION),
        ("working_draft.yaml", W3C_WORKING_DRAFT),
        ("_status.yaml", W3C_STATUS),
    ],
    "calconnect_pfs" => [
        ("standard.yaml", CALCONNECT_PFS_STANDARD),
        ("_negative.yaml", CALCONNECT_PFS_NEGATIVE),
        ("_status.yaml", CALCONNECT_PFS_STATUS),
    ],
    "bsi_pfs" => [
        ("adopted_european_norm.yaml", BSI_PFS_ADOPTED_EUROPEAN_NORM),
        ("adopted_international_standard.yaml", BSI_PFS_ADOPTED_INTERNATIONAL_STANDARD),
        ("amendment.yaml", BSI_PFS_AMENDMENT),
        ("british_standard.yaml", BSI_PFS_BRITISH_STANDARD),
        ("consolidated_identifier.yaml", BSI_PFS_CONSOLIDATED_IDENTIFIER),
        ("draft_document.yaml", BSI_PFS_DRAFT_DOCUMENT),
        ("publicly_available_specification.yaml", BSI_PFS_PUBLICLY_AVAILABLE_SPECIFICATION),
        ("published_document.yaml", BSI_PFS_PUBLISHED_DOCUMENT),
        ("standalone_amendment.yaml", BSI_PFS_STANDALONE_AMENDMENT),
        ("technical_specification.yaml", BSI_PFS_TECHNICAL_SPECIFICATION),
        ("addendum_document.yaml", BSI_PFS_ADDENDUM_DOCUMENT),
        ("flex.yaml", BSI_PFS_FLEX),
        ("index.yaml", BSI_PFS_INDEX),
        ("test_method.yaml", BSI_PFS_TEST_METHOD),
        ("_negative.yaml", BSI_PFS_NEGATIVE),
        ("_status.yaml", BSI_PFS_STATUS),
    ],
    "etsi_pfs" => [
        ("etsi_standard.yaml", ETSI_PFS_ETSI_STANDARD),
        ("amendment.yaml", ETSI_PFS_AMENDMENT),
        ("corrigendum.yaml", ETSI_PFS_CORRIGENDUM),
        ("_status.yaml", ETSI_PFS_STATUS),
    ],
    "api" => [
        ("bulletin.yaml", API_BULLETIN),
        ("continuous_operations_standard.yaml", API_CONTINUOUS_OPERATIONS_STANDARD),
        ("mpms.yaml", API_MPMS),
        ("publication.yaml", API_PUBLICATION),
        ("recommended_practice.yaml", API_RECOMMENDED_PRACTICE),
        ("specification.yaml", API_SPECIFICATION),
        ("standard.yaml", API_STANDARD),
        ("technical_report.yaml", API_TECHNICAL_REPORT),
        ("typeless_standard.yaml", API_TYPELESS_STANDARD),
        ("_status.yaml", API_STATUS),
    ],
    "amca" => [
        ("interpretation.yaml", AMCA_INTERPRETATION),
        ("publication.yaml", AMCA_PUBLICATION),
        ("standard.yaml", AMCA_STANDARD),
        ("_negative.yaml", AMCA_NEGATIVE),
        ("_status.yaml", AMCA_STATUS),
    ],
    "nesc" => [
        ("nesc_edition.yaml", NESC_EDITION),
        ("nesc_handbook.yaml", NESC_HANDBOOK),
        ("nesc_preprint.yaml", NESC_PREPRINT),
        ("nesc_redline.yaml", NESC_REDLINE),
        ("nesc_standard.yaml", NESC_STANDARD),
    ],
    "ire" => [("ire.yaml", IRE_IRE)],
    "ansi" => [("standard.yaml", ANSI_STANDARD), ("_status.yaml", ANSI_STATUS)],
    "ecma" => [
        ("memento.yaml", ECMA_MEMENTO),
        ("standard.yaml", ECMA_STANDARD),
        ("technical_report.yaml", ECMA_TECHNICAL_REPORT),
        ("_status.yaml", ECMA_STATUS),
    ],
    "gb" => [
        ("all_parts.yaml", GB_ALL_PARTS),
        ("standard.yaml", GB_STANDARD),
        ("_negative.yaml", GB_NEGATIVE),
        ("_status.yaml", GB_STATUS),
    ],
    "gost" => [
        ("harmonized.yaml", GOST_HARMONIZED),
        ("identical_adoption.yaml", GOST_IDENTICAL_ADOPTION),
        ("interstate_standard.yaml", GOST_INTERSTATE_STANDARD),
        ("national_standard.yaml", GOST_NATIONAL_STANDARD),
        ("_status.yaml", GOST_STATUS),
    ],
    "cen_cenelec" => [
        ("amendment.yaml", CEN_AMENDMENT),
        ("adopted_european_norm.yaml", CEN_ADOPTED_EUROPEAN_NORM),
        ("cen_report.yaml", CEN_CEN_REPORT),
        ("cen_workshop_agreement.yaml", CEN_CEN_WORKSHOP_AGREEMENT),
        ("consolidated_identifier.yaml", CEN_CONSOLIDATED_IDENTIFIER),
        ("corrigendum.yaml", CEN_CORRIGENDUM),
        ("european_norm.yaml", CEN_EUROPEAN_NORM),
        ("european_prestandard.yaml", CEN_EUROPEAN_PRESTANDARD),
        ("european_specification.yaml", CEN_EUROPEAN_SPECIFICATION),
        ("fragment.yaml", CEN_FRAGMENT),
        ("guide.yaml", CEN_GUIDE),
        ("harmonization_document.yaml", CEN_HARMONIZATION_DOCUMENT),
        ("technical_report.yaml", CEN_TECHNICAL_REPORT),
        ("technical_specification.yaml", CEN_TECHNICAL_SPECIFICATION),
        ("_negative.yaml", CEN_NEGATIVE),
        ("_status.yaml", CEN_STATUS),
    ],
    "cen_pfs" => [
        ("adopted_european_norm.yaml", CEN_PFS_ADOPTED_EUROPEAN_NORM),
        ("amendment.yaml", CEN_PFS_AMENDMENT),
        ("cen_report.yaml", CEN_PFS_CEN_REPORT),
        ("cen_workshop_agreement.yaml", CEN_PFS_CEN_WORKSHOP_AGREEMENT),
        ("consolidated_identifier.yaml", CEN_PFS_CONSOLIDATED_IDENTIFIER),
        ("corrigendum.yaml", CEN_PFS_CORRIGENDUM),
        ("european_norm.yaml", CEN_PFS_EUROPEAN_NORM),
        ("european_prestandard.yaml", CEN_PFS_EUROPEAN_PRESTANDARD),
        ("european_specification.yaml", CEN_PFS_EUROPEAN_SPECIFICATION),
        ("fragment.yaml", CEN_PFS_FRAGMENT),
        ("guide.yaml", CEN_PFS_GUIDE),
        ("harmonization_document.yaml", CEN_PFS_HARMONIZATION_DOCUMENT),
        ("technical_report.yaml", CEN_PFS_TECHNICAL_REPORT),
        ("technical_specification.yaml", CEN_PFS_TECHNICAL_SPECIFICATION),
        ("_negative.yaml", CEN_PFS_NEGATIVE),
        ("_status.yaml", CEN_PFS_STATUS),
    ],
    "evs" => [
        ("estonian_standard.yaml", EVS_ESTONIAN_STANDARD),
        ("international_adoption.yaml", EVS_INTERNATIONAL_ADOPTION),
        ("national_adoption.yaml", EVS_NATIONAL_ADOPTION),
        ("_status.yaml", EVS_STATUS),
    ],
    "ccsds" => [
        ("base.yaml", CCSDS_BASE),
        ("corrigendum.yaml", CCSDS_CORRIGENDUM),
        ("_status.yaml", CCSDS_STATUS),
    ],
    "plateau" => [
        ("handbook.yaml", PLATEAU_HANDBOOK),
        ("technical_report.yaml", PLATEAU_TECHNICAL_REPORT),
        ("_status.yaml", PLATEAU_STATUS),
    ],
    "jis" => [
        ("amendment.yaml", JIS_AMENDMENT),
        ("japanese_industrial_standard.yaml", JIS_JAPANESE_INDUSTRIAL_STANDARD),
        ("welding_engineering_standard.yaml", JIS_WELDING_ENGINEERING_STANDARD),
        ("welding_engineering_technical_report.yaml", JIS_WELDING_ENGINEERING_TECHNICAL_REPORT),
        ("welding_engineering_technical_specification.yaml", JIS_WELDING_ENGINEERING_TECHNICAL_SPECIFICATION),
        ("_status.yaml", JIS_STATUS),
    ],
    "etsi" => [
        ("amendment.yaml", ETSI_AMENDMENT),
        ("corrigendum.yaml", ETSI_CORRIGENDUM),
        ("etsi_standard.yaml", ETSI_ETSI_STANDARD),
        ("_status.yaml", ETSI_STATUS),
    ],
    "eu" => [
        ("regulation.yaml", EU_REGULATION),
        ("directive.yaml", EU_DIRECTIVE),
        ("decision.yaml", EU_DECISION),
        ("_negative.yaml", EU_NEGATIVE),
        ("_status.yaml", EU_STATUS),
    ],
    "arxiv" => [
        ("eprint.yaml", ARXIV_EPRINT),
        ("_negative.yaml", ARXIV_NEGATIVE),
        ("_status.yaml", ARXIV_STATUS),
    ],
    "wmo" => [
        ("annex.yaml", WMO_ANNEX),
        ("publication.yaml", WMO_PUBLICATION),
        ("standard.yaml", WMO_STANDARD),
        ("_negative.yaml", WMO_NEGATIVE),
        ("_status.yaml", WMO_STATUS),
    ],
    "iho" => [
        ("bathymetric.yaml", IHO_BATHYMETRIC),
        ("capacity_building.yaml", IHO_CAPACITY_BUILDING),
        ("miscellaneous.yaml", IHO_MISCELLANEOUS),
        ("publication.yaml", IHO_PUBLICATION),
        ("standard.yaml", IHO_STANDARD),
        ("_negative.yaml", IHO_NEGATIVE),
        ("_status.yaml", IHO_STATUS),
    ],
    "iala" => [
        ("annex.yaml", IALA_ANNEX),
        ("general_assembly.yaml", IALA_GENERAL_ASSEMBLY),
        ("guideline.yaml", IALA_GUIDELINE),
        ("letter.yaml", IALA_LETTER),
        ("manual.yaml", IALA_MANUAL),
        ("model_course.yaml", IALA_MODEL_COURSE),
        ("product_specification.yaml", IALA_PRODUCT_SPECIFICATION),
        ("publication.yaml", IALA_PUBLICATION),
        ("recommendation.yaml", IALA_RECOMMENDATION),
        ("standard.yaml", IALA_STANDARD),
        ("_negative.yaml", IALA_NEGATIVE),
        ("_status.yaml", IALA_STATUS),
    ],
    "iso" => [
        ("amendment.yaml", ISO_AMENDMENT),
        ("bundled_identifier.yaml", ISO_BUNDLED_IDENTIFIER),
        ("corrigendum.yaml", ISO_CORRIGENDUM),
        ("data.yaml", ISO_DATA),
        ("directives.yaml", ISO_DIRECTIVES),
        ("directives_supplement.yaml", ISO_DIRECTIVES_SUPPLEMENT),
        ("guide.yaml", ISO_GUIDE),
        ("international_standard.yaml", ISO_INTERNATIONAL_STANDARD),
        ("international_standardized_profile.yaml", ISO_INTERNATIONAL_STANDARDIZED_PROFILE),
        ("international_workshop_agreement.yaml", ISO_INTERNATIONAL_WORKSHOP_AGREEMENT),
        ("pas.yaml", ISO_PAS),
        ("recommendation.yaml", ISO_RECOMMENDATION),
        ("tc_document.yaml", ISO_TC_DOCUMENT),
        ("technical_report.yaml", ISO_TECHNICAL_REPORT),
        ("technical_specification.yaml", ISO_TECHNICAL_SPECIFICATION),
        ("technology_trends_assessments.yaml", ISO_TECHNOLOGY_TRENDS_ASSESSMENTS),
        ("_negative.yaml", ISO_NEGATIVE),
        ("_status.yaml", ISO_STATUS),
    ],
    "nema" => [
        ("standard.yaml", NEMA_STANDARD),
        ("_status.yaml", NEMA_STATUS),
    ],
    "ieee" => [
        ("adopted_standard.yaml", IEEE_ADOPTED_STANDARD),
        ("aiee.yaml", IEEE_AIEE),
        ("amendment.yaml", IEEE_AMENDMENT),
        ("conformance_identifier.yaml", IEEE_CONFORMANCE_IDENTIFIER),
        ("corrigendum.yaml", IEEE_CORRIGENDUM),
        ("csa_dual_published.yaml", IEEE_CSA_DUAL_PUBLISHED),
        ("dual_published.yaml", IEEE_DUAL_PUBLISHED),
        ("iec_ieee_copublished.yaml", IEEE_IEC_IEEE_COPUBLISHED),
        ("interpretation_identifier.yaml", IEEE_INTERPRETATION_IDENTIFIER),
        ("ire.yaml", IEEE_IRE),
        ("joint_development.yaml", IEEE_JOINT_DEVELOPMENT),
        ("multi_numbered_identifier.yaml", IEEE_MULTI_NUMBERED_IDENTIFIER),
        ("nesc_edition.yaml", IEEE_NESC_EDITION),
        ("nesc_handbook.yaml", IEEE_NESC_HANDBOOK),
        ("nesc_preprint.yaml", IEEE_NESC_PREPRINT),
        ("nesc_redline.yaml", IEEE_NESC_REDLINE),
        ("nesc_standard.yaml", IEEE_NESC_STANDARD),
        ("project_draft_identifier.yaml", IEEE_PROJECT_DRAFT_IDENTIFIER),
        ("si_standard.yaml", IEEE_SI_STANDARD),
        ("standard.yaml", IEEE_STANDARD),
        ("_negative.yaml", IEEE_NEGATIVE),
        ("_status.yaml", IEEE_STATUS),
    ],
    "itu" => [
        ("addendum.yaml", ITU_ADDENDUM),
        ("amendment.yaml", ITU_AMENDMENT),
        ("annex.yaml", ITU_ANNEX),
        ("annex_of_recommendation.yaml", ITU_ANNEX_OF_RECOMMENDATION),
        ("appendix_of_recommendation.yaml", ITU_APPENDIX_OF_RECOMMENDATION),
        ("combined_identifier.yaml", ITU_COMBINED_IDENTIFIER),
        ("corrigendum.yaml", ITU_CORRIGENDUM),
        ("errata.yaml", ITU_ERRATA),
        ("handbook.yaml", ITU_HANDBOOK),
        ("question.yaml", ITU_QUESTION),
        ("radio_regulations.yaml", ITU_RADIO_REGULATIONS),
        ("recommendation.yaml", ITU_RECOMMENDATION),
        ("report.yaml", ITU_REPORT),
        ("resolution.yaml", ITU_RESOLUTION),
        ("special_publication.yaml", ITU_SPECIAL_PUBLICATION),
        ("supplement.yaml", ITU_SUPPLEMENT),
        ("_status.yaml", ITU_STATUS),
    ],
    "nist" => [
        ("_status.yaml", NIST_STATUS),
        ("circular.yaml", NIST_CIRCULAR),
        ("commercial_standard.yaml", NIST_COMMERCIAL_STANDARD),
        ("commercial_standard_emergency.yaml", NIST_COMMERCIAL_STANDARD_EMERGENCY),
        ("commercial_standards_monthly.yaml", NIST_COMMERCIAL_STANDARDS_MONTHLY),
        ("crpl_report.yaml", NIST_CRPL_REPORT),
        ("federal_information_processing_standards.yaml", NIST_FEDERAL_INFORMATION_PROCESSING_STANDARDS),
        ("grant_contractor_report.yaml", NIST_GRANT_CONTRACTOR_REPORT),
        ("handbook.yaml", NIST_HANDBOOK),
        ("identifier.yaml", NIST_IDENTIFIER),
        ("interagency_report.yaml", NIST_INTERAGENCY_REPORT),
        ("letter_circular.yaml", NIST_LETTER_CIRCULAR),
        ("miscellaneous_publication.yaml", NIST_MISCELLANEOUS_PUBLICATION),
        ("monograph.yaml", NIST_MONOGRAPH),
        ("ncstar.yaml", NIST_NCSTAR),
        ("nsrds.yaml", NIST_NSRDS),
        ("owmwp.yaml", NIST_OWMWP),
        ("report.yaml", NIST_REPORT),
        ("special_publication.yaml", NIST_SPECIAL_PUBLICATION),
        ("technical_note.yaml", NIST_TECHNICAL_NOTE),
    ],
    "bsi" => [
        ("_negative.yaml", BSI_NEGATIVE),
        ("_status.yaml", BSI_STATUS),
        ("addendum_document.yaml", BSI_ADDENDUM_DOCUMENT),
        ("adopted_european_norm.yaml", BSI_ADOPTED_EUROPEAN_NORM),
        ("adopted_international_standard.yaml", BSI_ADOPTED_INTERNATIONAL_STANDARD),
        ("aerospace_standard.yaml", BSI_AEROSPACE_STANDARD),
        ("british_standard.yaml", BSI_BRITISH_STANDARD),
        ("bundled_identifier.yaml", BSI_BUNDLED_IDENTIFIER),
        ("committee_document.yaml", BSI_COMMITTEE_DOCUMENT),
        ("consolidated_identifier.yaml", BSI_CONSOLIDATED_IDENTIFIER),
        ("detailed_specification.yaml", BSI_DETAILED_SPECIFICATION),
        ("disc.yaml", BSI_DISC),
        ("draft_document.yaml", BSI_DRAFT_DOCUMENT),
        ("expert_commentary.yaml", BSI_EXPERT_COMMENTARY),
        ("explanatory_supplement.yaml", BSI_EXPLANATORY_SUPPLEMENT),
        ("flex.yaml", BSI_FLEX),
        ("index.yaml", BSI_INDEX),
        ("method.yaml", BSI_METHOD),
        ("national_annex.yaml", BSI_NATIONAL_ANNEX),
        ("publicly_available_specification.yaml", BSI_PUBLICLY_AVAILABLE_SPECIFICATION),
        ("published_document.yaml", BSI_PUBLISHED_DOCUMENT),
        ("section.yaml", BSI_SECTION),
        ("set.yaml", BSI_SET),
        ("standalone_amendment.yaml", BSI_STANDALONE_AMENDMENT),
        ("supplement_document.yaml", BSI_SUPPLEMENT_DOCUMENT),
        ("supplementary_index.yaml", BSI_SUPPLEMENTARY_INDEX),
        ("technical_specification.yaml", BSI_TECHNICAL_SPECIFICATION),
        ("test_method.yaml", BSI_TEST_METHOD),
        ("value_added_publication.yaml", BSI_VALUE_ADDED_PUBLICATION),
    ],
    "asme" => [
        ("_status.yaml", ASME_STATUS),
        ("standard.yaml", ASME_STANDARD),
    ],
    "jcgm" => [
        ("_status.yaml", JCGM_STATUS),
        ("amendment.yaml", JCGM_AMENDMENT),
        ("corrigendum.yaml", JCGM_CORRIGENDUM),
        ("guide.yaml", JCGM_GUIDE),
        ("gum_guide.yaml", JCGM_GUM_GUIDE),
        ("meeting.yaml", JCGM_MEETING),
    ],
    "omg" => [
        ("_negative.yaml", OMG_NEGATIVE),
        ("_status.yaml", OMG_STATUS),
        ("specification.yaml", OMG_SPECIFICATION),
    ],
    "sae" => [
        ("_status.yaml", SAE_STATUS),
        ("identifier.yaml", SAE_IDENTIFIER),
        ("_negative.yaml", SAE_NEGATIVE),
    ],
    "astm" => [
        ("_status.yaml", ASTM_STATUS),
        ("adjunct.yaml", ASTM_ADJUNCT),
        ("data_series.yaml", ASTM_DATA_SERIES),
        ("iso_dual_published.yaml", ASTM_ISO_DUAL_PUBLISHED),
        ("manual.yaml", ASTM_MANUAL),
        ("monograph.yaml", ASTM_MONOGRAPH),
        ("research_report.yaml", ASTM_RESEARCH_REPORT),
        ("standard.yaml", ASTM_STANDARD),
        ("technical_report.yaml", ASTM_TECHNICAL_REPORT),
        ("work_in_progress.yaml", ASTM_WORK_IN_PROGRESS),
    ],
    "tgpp" => [
        ("_status.yaml", TGPP_STATUS),
        ("technical_report.yaml", TGPP_TECHNICAL_REPORT),
        ("technical_specification.yaml", TGPP_TECHNICAL_SPECIFICATION),
    ],
    "idf" => [
        ("_status.yaml", IDF_STATUS),
        ("all_parts.yaml", IDF_ALL_PARTS),
        ("amendment.yaml", IDF_AMENDMENT),
        ("corrigendum.yaml", IDF_CORRIGENDUM),
        ("international_standard.yaml", IDF_INTERNATIONAL_STANDARD),
        ("reviewed_method.yaml", IDF_REVIEWED_METHOD),
        ("_negative.yaml", IDF_NEGATIVE),
    ],
    "csa" => [
        ("_status.yaml", CSA_STATUS),
        ("_negative.yaml", CSA_NEGATIVE),
        ("bundled.yaml", CSA_BUNDLED),
        ("canadian_adopted.yaml", CSA_CANADIAN_ADOPTED),
        ("cec.yaml", CSA_CEC),
        ("combined.yaml", CSA_COMBINED),
        ("csa_adopted.yaml", CSA_CSA_ADOPTED),
        ("package.yaml", CSA_PACKAGE),
        ("series.yaml", CSA_SERIES),
        ("standard.yaml", CSA_STANDARD),
    ],
    "cie" => [
        ("_status.yaml", CIE_STATUS),
        ("bundle.yaml", CIE_BUNDLE),
        ("conference.yaml", CIE_CONFERENCE),
        ("corrigendum.yaml", CIE_CORRIGENDUM),
        ("dual_published.yaml", CIE_DUAL_PUBLISHED),
        ("identical.yaml", CIE_IDENTICAL),
        ("joint_published.yaml", CIE_JOINT_PUBLISHED),
        ("proceedings.yaml", CIE_PROCEEDINGS),
        ("standard.yaml", CIE_STANDARD),
        ("supplement.yaml", CIE_SUPPLEMENT),
        ("tutorial_bundle.yaml", CIE_TUTORIAL_BUNDLE),
    ],
    "bipm" => [
        ("_status.yaml", BIPM_STATUS),
        ("_negative.yaml", BIPM_NEGATIVE),
        ("committee_document.yaml", BIPM_COMMITTEE_DOCUMENT),
        ("guide.yaml", BIPM_GUIDE),
        ("meeting.yaml", BIPM_MEETING),
        ("mep.yaml", BIPM_MEP),
        ("metrologia_article.yaml", BIPM_METROLOGIA_ARTICLE),
        ("si_brochure.yaml", BIPM_SI_BROCHURE),
    ],
    "easc" => [
        ("_status.yaml", EASC_STATUS),
        ("pmg.yaml", EASC_PMG),
        ("rmg.yaml", EASC_RMG),
    ],
    "calconnect" => [
        ("_status.yaml", CALCONNECT_STATUS),
        ("_negative.yaml", CALCONNECT_NEGATIVE),
        ("standard.yaml", CALCONNECT_STANDARD),
    ],
    "asd_stan" => [
        ("_status.yaml", ASD_STAN_STATUS),
        ("european_standard.yaml", ASD_STAN_EUROPEAN_STANDARD),
        ("ips_specification.yaml", ASD_STAN_IPS_SPECIFICATION),
        ("proposed_european_standard.yaml", ASD_STAN_PROPOSED_EUROPEAN_STANDARD),
        ("safety_management_standard.yaml", ASD_STAN_SAFETY_MANAGEMENT_STANDARD),
        ("simplified_technical_english.yaml", ASD_STAN_SIMPLIFIED_TECHNICAL_ENGLISH),
        ("technical_report.yaml", ASD_STAN_TECHNICAL_REPORT),
    ],
    "aia" => [
        ("_status.yaml", AIA_STATUS),
        ("military_standard.yaml", AIA_MILITARY_STANDARD),
        ("part_standard.yaml", AIA_PART_STANDARD),
        ("report.yaml", AIA_REPORT),
        ("specification.yaml", AIA_SPECIFICATION),
    ],
    "aami" => [
        ("_status.yaml", AAMI_STATUS),
        ("_negative.yaml", AAMI_NEGATIVE),
        ("standard.yaml", AAMI_STANDARD),
    ],
    "ul" => [
        ("_status.yaml", UL_STATUS),
        ("_negative.yaml", UL_NEGATIVE),
        ("standard.yaml", UL_STANDARD),
    ],
    "adobe" => [
        ("_status.yaml", ADOBE_STATUS),
        ("tech_note.yaml", ADOBE_TECH_NOTE),
    ],
    "ashrae" => [
        ("_status.yaml", ASHRAE_STATUS),
        ("addenda_package.yaml", ASHRAE_ADDENDA_PACKAGE),
        ("addendum.yaml", ASHRAE_ADDENDUM),
        ("combined_addenda.yaml", ASHRAE_COMBINED_ADDENDA),
        ("errata.yaml", ASHRAE_ERRATA),
        ("guideline.yaml", ASHRAE_GUIDELINE),
        ("interpretation.yaml", ASHRAE_INTERPRETATION),
        ("standard.yaml", ASHRAE_STANDARD),
    ],
    "oiml" => [
        ("_status.yaml", OIML_STATUS),
        ("_negative.yaml", OIML_NEGATIVE),
        ("amendment.yaml", OIML_AMENDMENT),
        ("annex.yaml", OIML_ANNEX),
        ("basic_publication.yaml", OIML_BASIC_PUBLICATION),
        ("certification_system.yaml", OIML_CERTIFICATION_SYSTEM),
        ("document.yaml", OIML_DOCUMENT),
        ("dual_published.yaml", OIML_DUAL_PUBLISHED),
        ("expert_report.yaml", OIML_EXPERT_REPORT),
        ("guide.yaml", OIML_GUIDE),
        ("recommendation.yaml", OIML_RECOMMENDATION),
        ("seminar_report.yaml", OIML_SEMINAR_REPORT),
        ("vocabulary.yaml", OIML_VOCABULARY),
    ],
);

/// The doi vendored slice (the bootstrap flavor's accessor, kept for
/// parity).
pub fn doi_vendored() -> Result<FlavorCorpus> {
    vendored_corpus("doi").expect("doi slice is vendored")
}

/// Read the `_status.yaml` gate.
fn status_from_yaml(text: &str, path: &str) -> Result<Status> {
    let doc = YamlLoader::load_from_str(text)
        .map_err(|err| corpus_error(path, format!("invalid YAML: {err}")))?
        .into_iter()
        .find(|doc| !matches!(doc, Yaml::Null | Yaml::BadValue))
        .ok_or_else(|| corpus_error(path, "no status document"))?;
    let clean = doc["clean"]
        .as_bool()
        .ok_or_else(|| corpus_error(path, "status has no clean flag"))?;
    let known_mismatches = doc["known_mismatches"].as_i64().unwrap_or(0).max(0) as u64;
    Ok(Status {
        clean,
        known_mismatches,
    })
}

// ---------------------------------------------------------------------------
// YAML -> corpus rows
// ---------------------------------------------------------------------------

fn cases_from_yaml(text: &str, path: &str) -> Result<Vec<CorpusCase>> {
    let docs = YamlLoader::load_from_str(text)
        .map_err(|err| corpus_error(path, format!("invalid YAML: {err}")))?;
    let mut cases = Vec::new();
    for doc in &docs {
        let rows = match doc {
            Yaml::Array(rows) => rows.as_slice(),
            Yaml::Null | Yaml::BadValue => continue,
            Yaml::Hash(_) => std::slice::from_ref(doc),
            other => {
                return Err(corpus_error(
                    path,
                    format!("unexpected document shape {other:?}"),
                ))
            }
        };
        for row in rows {
            cases.push(row_to_case(row, path)?);
        }
    }
    Ok(cases)
}

/// Map one wire row to a [`CorpusCase`].
fn row_to_case(row: &Yaml, path: &str) -> Result<CorpusCase> {
    let hash = row
        .as_hash()
        .ok_or_else(|| corpus_error(path, "row is not a mapping"))?;
    let field = |key: &str| hash.get(&Yaml::String(key.to_string()));

    let id = field("id")
        .and_then(Yaml::as_str)
        .ok_or_else(|| corpus_error(path, "row has no string id"))?
        .to_string();

    let identifier = field("identifier").map(yaml_to_json);
    let representations = field("representations");
    let human = representations
        .and_then(|r| r["human"].as_str())
        .map(str::to_string);
    let urn = representations
        .and_then(|r| r["urn"].as_str())
        .map(str::to_string);

    let aliases = match field("non_normalized_aliases") {
        None | Some(Yaml::Null) | Some(Yaml::BadValue) => Vec::new(),
        Some(Yaml::Array(items)) => items
            .iter()
            .map(|alias| {
                let spelling = alias["spelling"]
                    .as_str()
                    .ok_or_else(|| corpus_error(path, format!("{id}: alias has no spelling")))?
                    .to_string();
                let rounds = alias["rounds"].as_i64().unwrap_or(1).max(1) as u32;
                Ok(Alias { spelling, rounds })
            })
            .collect::<Result<Vec<_>>>()?,
        Some(other) => {
            return Err(corpus_error(
                path,
                format!("{id}: non_normalized_aliases is {other:?}"),
            ))
        }
    };

    let expect_error = !matches!(
        field("expect").map(|expect| &expect["error"]),
        None | Some(Yaml::Null) | Some(Yaml::BadValue)
    );

    let quarantined = identifier.is_none() && !expect_error;
    let review = field("review").and_then(Yaml::as_str).map(str::to_string);

    Ok(CorpusCase {
        id,
        identifier,
        human,
        urn,
        aliases,
        input: field("input").and_then(Yaml::as_str).map(str::to_string),
        expect_error,
        quarantined,
        render_unreparseable: matches!(field("render_unreparseable"), Some(Yaml::Boolean(true))),
        review,
    })
}

/// Convert a YAML node to JSON for the hash comparison. YAML reals go
/// through f64; the corpus holds strings and integers in practice.
fn yaml_to_json(value: &Yaml) -> Value {
    match value {
        Yaml::Null | Yaml::BadValue | Yaml::Alias(_) => Value::Null,
        Yaml::Boolean(b) => Value::Bool(*b),
        Yaml::Integer(i) => Value::Number((*i).into()),
        // A YAML 1.1 real carries a dot (`1.5`, `1.0e5`); a dot-less
        // `102E-42` is a plain string the writer left unquoted (Psych and
        // PyYAML both read it as a string), which yaml-rust2 reads as a
        // float — restore the string reading so the corpus value is the
        // one the reference sees.
        Yaml::Real(text) if !text.contains('.') => Value::String(text.clone()),
        Yaml::Real(text) => text
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Yaml::String(s) => Value::String(s.clone()),
        Yaml::Array(items) => Value::Array(items.iter().map(yaml_to_json).collect()),
        Yaml::Hash(map) => {
            let mut object = serde_json::Map::new();
            for (key, member) in map {
                let key = match key {
                    Yaml::String(s) => s.clone(),
                    Yaml::Integer(i) => i.to_string(),
                    other => format!("{other:?}"),
                };
                object.insert(key, yaml_to_json(member));
            }
            Value::Object(object)
        }
    }
}

fn corpus_error(path: &str, detail: impl Into<String>) -> Error {
    Error::Corpus {
        path: path.to_string(),
        detail: detail.into(),
    }
}

// ---------------------------------------------------------------------------
// The checker
// ---------------------------------------------------------------------------

/// Per-category measurement counters (the honest counts a run reports).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Successful parses of positive inputs and alias spellings.
    pub parsed: u64,
    /// Rejected negative inputs (expected-error rows that failed to
    /// parse, as required).
    pub rejected: u64,
    /// Human renders compared against the corpus.
    pub rendered: u64,
    /// Canonical hashes deep-compared against the corpus.
    pub hash_compared: u64,
    /// URNs compared against the corpus.
    pub urn_compared: u64,
    /// Deserialize round-trips checked (`from_hash(to_hash())`).
    pub deserialize_checked: u64,
}

/// Check one corpus case: parse → render → compare. Returns the
/// mismatch list (empty means passing).
///
/// Mirrors pubid-ts `checkCase` field for field: canonical hash, human,
/// urn, every non-normalized alias (multi-round chains re-walk the
/// render/parse round per `rounds`), then the deserialize round-trip.
fn check_case(case: &CorpusCase, flavor: &dyn FlavorImpl, tally: &mut Tally) -> Vec<String> {
    let mut mismatches = Vec::new();
    let label = &case.id;

    let Some(human) = case.human.as_deref() else {
        mismatches.push(format!("{} has no representations.human", case.id));
        return mismatches;
    };

    let identifier = match flavor.parse(human) {
        Ok(identifier) => {
            tally.parsed += 1;
            identifier
        }
        Err(err) => {
            mismatches.push(format!("{label} raised {err}"));
            return mismatches;
        }
    };

    let hash = identifier.to_hash();
    if let Some(expected) = &case.identifier {
        tally.hash_compared += 1;
        // The identity compare rides the equality law of the document
        // graph (pubid#806): the edges are equality-ignored, so a row
        // that predates the graph and a parse that derives them stay
        // one document — while every set the row attests must agree
        // exactly (the future corpus gate for the relations rounds).
        // Neither side carrying any `relations` key (the common
        // slice) skips the strip-and-walk entirely.
        let matches =
            if crate::relation::has_relations(&hash) || crate::relation::has_relations(expected) {
                crate::relation::equality_form(&hash) == crate::relation::equality_form(expected)
                    && crate::relation::relations_attested_match(&hash, expected)
            } else {
                hash == *expected
            };
        if !matches {
            mismatches.push(format!("{label} canonical hash"));
        }
    }

    tally.rendered += 1;
    if identifier.to_human() != human {
        mismatches.push(format!("{label} human"));
    }

    if let Some(expected_urn) = &case.urn {
        match identifier.to_urn() {
            Some(urn) => {
                tally.urn_compared += 1;
                if &urn != expected_urn {
                    mismatches.push(format!("{label} urn"));
                }
            }
            None => mismatches.push(format!("{label} urn absent")),
        }
    }

    for alias in &case.aliases {
        let chain = (0..alias.rounds).try_fold(alias.spelling.clone(), |input, _| {
            flavor.parse(&input).map(|parsed| {
                tally.parsed += 1;
                parsed.to_human()
            })
        });
        match chain {
            Ok(rendered) => {
                tally.rendered += 1;
                if rendered != human {
                    mismatches.push(format!("{label} alias {}", alias.spelling));
                }
            }
            Err(err) => {
                mismatches.push(format!("{label} alias {} raised {err}", alias.spelling));
            }
        }
    }

    match Identifier::from_hash(&hash) {
        Ok(rebuilt) => {
            tally.deserialize_checked += 1;
            if rebuilt.to_hash() != hash {
                mismatches.push(format!("{label} deserialize"));
            }
        }
        Err(err) => mismatches.push(format!("{label} deserialize raised {err}")),
    }

    mismatches
}

/// The conformance verdict for one flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Every gated case passed.
    Pass,
    /// A clean flavor has failures.
    Fail,
    /// The flavor's ledger is dirty; its shape is recorded, not gated.
    Ledger,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Pass => write!(f, "pass"),
            Outcome::Fail => write!(f, "fail"),
            Outcome::Ledger => write!(f, "ledger"),
        }
    }
}

/// The run report for one flavor.
#[derive(Debug, Clone)]
pub struct FlavorReport {
    /// The flavor name.
    pub flavor: String,
    /// The verdict.
    pub outcome: Outcome,
    /// Gated positive cases that were checked.
    pub cases: u64,
    /// Expected-error rows checked.
    pub errors: u64,
    /// Quarantined (reference-debt) rows skipped.
    pub quarantined: u64,
    /// Review-flagged rows skipped (never gated).
    pub review: u64,
    /// Negative rows that carry no error expectation (the exporter's
    /// reclassify alarms; counted, not gated).
    pub reclassified: u64,
    /// Positive rows that must parse but were skipped as unimplemented.
    pub unimplemented: u64,
    /// The measurement counters.
    pub tally: Tally,
    /// The ledger's documented known-mismatch count (0 when clean or
    /// absent) — the ceiling a ledgered flavor's failures must stay
    /// under to be at parity with the reference's documented state.
    pub known_mismatches: u64,
    /// Pending-marked gated cases that still mismatch (recorded debt,
    /// not gated).
    pub pending: u64,
    /// Pending-marked gated cases that now PASS — the cleanup alarm:
    /// the marker must be removed.
    pub pending_satisfied: u64,
    /// The ids behind [`FlavorReport::pending_satisfied`], in row
    /// order, for the alarm lines.
    pub pending_satisfied_ids: Vec<String>,
    /// The mismatch list.
    pub failures: Vec<String>,
}

/// Run one flavor's corpus through its implementation. Pending marks
/// (`pending`) apply where the corpus may still record expectations
/// the implementation has outgrown — the testsuite-checkout runs; a
/// `None` runs every gated case unconditionally.
pub fn run_flavor(
    corpus: &FlavorCorpus,
    flavor: &dyn FlavorImpl,
    pending: Option<&PendingRegistry>,
) -> FlavorReport {
    let mut tally = Tally::default();
    let mut failures = Vec::new();
    let mut cases = 0u64;
    let mut errors = 0u64;
    let mut quarantined = 0u64;
    let mut review = 0u64;
    let mut reclassified = 0u64;
    let mut pending_marked = 0u64;
    let mut pending_satisfied = 0u64;
    let mut pending_satisfied_ids = Vec::new();

    for case in &corpus.positives {
        if case.review.is_some() {
            review += 1;
            continue;
        }
        if case.expect_error {
            errors += 1;
            if let Some(input) = &case.input {
                match flavor.parse(input) {
                    Ok(_) => failures.push(format!("{} unexpectedly parsed", case.id)),
                    Err(_) => tally.rejected += 1,
                }
            }
            continue;
        }
        if case.quarantined || case.render_unreparseable {
            quarantined += 1;
            continue;
        }
        cases += 1;
        let marked = pending
            .and_then(|registry| registry.for_case(&case.id))
            .is_some();
        let before = failures.len();
        failures.extend(check_case(case, flavor, &mut tally));
        if marked {
            if failures.len() > before {
                // Pending debt: the case still mismatches - recorded,
                // dropped from the failures that gate.
                failures.truncate(before);
                pending_marked += 1;
            } else {
                // Pending satisfied: the cleanup alarm names the id -
                // the marker must be removed.
                pending_satisfied += 1;
                pending_satisfied_ids.push(case.id.clone());
            }
        }
    }

    for row in &corpus.negatives {
        if !row.expect_error {
            reclassified += 1;
            continue;
        }
        let Some(input) = &row.input else {
            continue;
        };
        match flavor.parse(input) {
            Ok(_) => failures.push(format!("{} unexpectedly parsed", row.id)),
            Err(_) => tally.rejected += 1,
        }
    }

    let clean = corpus.status.map(|status| status.clean).unwrap_or(true);
    let known_mismatches = corpus
        .status
        .map(|status| status.known_mismatches)
        .unwrap_or(0);
    let outcome = if clean {
        if failures.is_empty() {
            Outcome::Pass
        } else {
            Outcome::Fail
        }
    } else {
        Outcome::Ledger
    };

    FlavorReport {
        flavor: corpus.flavor.clone(),
        outcome,
        cases,
        errors,
        quarantined,
        review,
        reclassified,
        unimplemented: 0,
        tally,
        known_mismatches,
        pending: pending_marked,
        pending_satisfied,
        pending_satisfied_ids,
        failures,
    }
}

/// The report for a flavor with no implementation yet: full corpus
/// footprint, never gates.
pub fn unimplemented_report(corpus: &FlavorCorpus) -> FlavorReport {
    FlavorReport {
        flavor: corpus.flavor.clone(),
        outcome: Outcome::Pass,
        cases: corpus
            .positives
            .iter()
            .filter(|case| case.human.is_some())
            .count() as u64,
        errors: corpus
            .negatives
            .iter()
            .filter(|row| row.expect_error)
            .count() as u64,
        quarantined: 0,
        review: 0,
        reclassified: corpus
            .negatives
            .iter()
            .filter(|row| !row.expect_error)
            .count() as u64,
        unimplemented: 1,
        tally: Tally::default(),
        known_mismatches: 0,
        pending: 0,
        pending_satisfied: 0,
        pending_satisfied_ids: Vec::new(),
        failures: Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Implementation-side pending markers
// ---------------------------------------------------------------------------

/// One pending entry: a corpus case this implementation explicitly
/// cannot handle yet. Visible debt — never a silent failure, never a
/// hidden pass.
#[derive(Debug, Clone)]
pub struct PendingEntry {
    /// One line, the root cause.
    pub reason: String,
    /// The contract id / hand-off the unmark waits on.
    pub reference: String,
}

/// The pending registry (`conformance/pending.yaml` at the
/// implementation repo root). Mirrors the gem's
/// `Pubid::Conformance::Pending`: entries need a reason and a ref, a
/// pending case that passes raises the pending-satisfied alarm, and a
/// mismatch inside a pending case is recorded as pending, not as a
/// failure.
#[derive(Debug, Clone, Default)]
pub struct PendingRegistry {
    entries: Vec<(String, PendingEntry)>,
}

impl PendingRegistry {
    /// Parse and validate a pending.yaml document. Entries without a
    /// reason or a ref are rejected at load.
    pub fn from_yaml(text: &str) -> Result<Self> {
        let mut entries = Vec::new();
        for doc in YamlLoader::load_from_str(text)
            .map_err(|err| Error::Corpus {
                path: "pending.yaml".to_string(),
                detail: format!("invalid YAML: {err}"),
            })?
            .into_iter()
        {
            let Yaml::Hash(map) = doc else {
                continue;
            };
            for (pattern, meta) in map {
                let Yaml::String(pattern) = pattern else {
                    return Err(pending_error("entry pattern is not a string"));
                };
                let Yaml::Hash(meta) = meta else {
                    return Err(pending_error(format!("{pattern}: entry is not a mapping")));
                };
                let field = |key: &str| {
                    meta.get(&Yaml::String(key.to_string()))
                        .and_then(Yaml::as_str)
                };
                let Some(reason) = field("reason") else {
                    return Err(pending_error(format!("{pattern}: entry needs a reason")));
                };
                let Some(reference) = field("ref") else {
                    return Err(pending_error(format!("{pattern}: entry needs a ref")));
                };
                entries.push((
                    pattern.to_string(),
                    PendingEntry {
                        reason: reason.to_string(),
                        reference: reference.to_string(),
                    },
                ));
            }
        }
        Ok(Self { entries })
    }

    /// The entry for a case id: the exact match, else the first
    /// pattern that matches (`*` and `?` wildcards, like
    /// `File.fnmatch` for the subset the file uses).
    pub fn for_case(&self, case_id: &str) -> Option<&PendingEntry> {
        self.entries
            .iter()
            .find(|(pattern, _)| pattern == case_id || glob_match(pattern, case_id))
            .map(|(_, entry)| entry)
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn pending_error(detail: impl Into<String>) -> Error {
    Error::Corpus {
        path: "pending.yaml".to_string(),
        detail: detail.into(),
    }
}

/// `File.fnmatch` subset: literal characters plus `*` (any run) and
/// `?` (one character). The registry holds literal ids in practice.
fn glob_match(pattern: &str, text: &str) -> bool {
    fn inner(mut p: &[u8], t: &[u8]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some(b'*') => {
                p = &p[1..];
                for skip in 0..=t.len() {
                    if inner(p, &t[skip..]) {
                        return true;
                    }
                }
                false
            }
            Some(b'?') => !t.is_empty() && inner(&p[1..], &t[1..]),
            Some(&c) => !t.is_empty() && t[0] == c && inner(&p[1..], &t[1..]),
        }
    }
    inner(pattern.as_bytes(), text.as_bytes())
}

#[cfg(test)]
mod pending_tests {
    use super::PendingRegistry;

    const REGISTRY: &str = "---\n\
        ansi.standard.0001: {reason: \"moved expectation\", since: \"2026-11-20\", ref: \"hand-off x\"}\n\
        \"ansi.*.0042\": {reason: \"glob row\", ref: \"hand-off y\"}\n";

    #[test]
    fn loads_exact_and_wildcard_entries() {
        let registry = PendingRegistry::from_yaml(REGISTRY).expect("loads");
        assert!(!registry.is_empty());
        assert_eq!(
            registry
                .for_case("ansi.standard.0001")
                .expect("exact")
                .reason,
            "moved expectation"
        );
        assert_eq!(
            registry
                .for_case("ansi.standard.0042")
                .expect("glob")
                .reference,
            "hand-off y"
        );
        assert!(registry.for_case("doi.resource.0001").is_none());
    }

    #[test]
    fn rejects_entries_without_reason_or_ref() {
        assert!(PendingRegistry::from_yaml("---\nansi.standard.0001: {ref: x}\n").is_err());
        assert!(PendingRegistry::from_yaml("---\nansi.standard.0001: {reason: y}\n").is_err());
    }

    #[test]
    fn an_empty_document_is_an_empty_registry() {
        let registry = PendingRegistry::from_yaml("---\n").expect("loads");
        assert!(registry.is_empty());
        assert!(registry.for_case("ansi.standard.0001").is_none());
    }
}

#[cfg(test)]
mod identity_tests {
    use super::{canonical_identity, Identifier};
    use crate::error::Result;

    /// The api flavor's raw parse: the alias spelling binds `year`, its
    /// canonical render binds `part` — the shape the resolution mirrors.
    fn raw_api(input: &str) -> Result<Identifier> {
        Ok(Identifier::Api(crate::api::ApiIdentifier::parse(input)?))
    }

    #[test]
    fn an_alias_spelling_resolves_to_the_canonical_identity() {
        let direct = raw_api("API Bull 97:2013").expect("parse");
        assert_eq!(
            direct.to_hash().get("year").and_then(|v| v.as_str()),
            Some("2013")
        );
        let resolved = canonical_identity("API Bull 97:2013", raw_api).expect("parse");
        assert_eq!(resolved.to_human(), "API BULL 97-2013");
        assert_eq!(
            resolved.to_hash().get("part").and_then(|v| v.as_str()),
            Some("2013")
        );
        assert!(resolved.to_hash().get("year").is_none());
        assert_eq!(resolved.to_urn().as_deref(), Some("urn:api:std:97:-2013"));
    }

    #[test]
    fn a_canonical_spelling_is_its_own_identity() {
        let resolved = canonical_identity("API BULL 97-2013", raw_api).expect("parse");
        assert_eq!(resolved, raw_api("API BULL 97-2013").expect("parse"));
    }

    #[test]
    fn a_render_that_does_not_re_parse_keeps_the_raw_parse() {
        // The resolution is a mirror, never a new rejection: when the
        // render does not read back, the raw parse stands.
        let parsed = raw_api("API MPMS CH 11.2.5").expect("parse");
        let raw = |input: &str| {
            if input == "API MPMS CH 11.2.5" {
                Ok(parsed.clone())
            } else {
                Err(crate::error::Error::MissingAttribute { capture: "number" })
            }
        };
        let resolved = canonical_identity("API MPMS CH 11.2.5", raw).expect("resolve");
        assert_eq!(resolved, parsed);
    }
}
