//! The idf flavor: the International Dairy Federation's standards — the
//! International Standards, the Reviewed Methods (`RM`), their typed-stage
//! draft ladders (`PWI` … `FDIS`, `PWI RM` … `PRF RM`, the withdrawal
//! stages), the stage iterations (`123.2`), the slash parts and subparts,
//! the amendment / corrigendum supplements and the `(all parts)` wrapper.
//!
//! The artifact binds one flat map (`publisher`, `number_with_part`,
//! `date`, `stage_iteration`, `type_with_stage`, `languages`,
//! `all_parts`) and, for a supplement, the base portion under `base_*`
//! names (the bindings cannot nest). The flavor layer mirrors
//! `Pubid::Idf::Builder`: `split_supplement_base` rebuilds the nested
//! base, the class comes off the typed-stage registry by the stage token
//! (an empty token is the published International Standard), the
//! `number_with_part` capture splits on its dashes into number / part /
//! subpart, and a trailing `(all parts)` wraps the document.
//!
//! The typed-stage registry (`Pubid::Idf.all_typed_stages`) drives the
//! three serialized components — `type` (`TypedStage#to_type`: the
//! stage's name, its abbreviation and its type code), `stage`
//! (`#to_stage`: the name, the stage code, the abbreviation and the
//! harmonized stages) and `typed_stage` itself — exactly as the reference
//! serializes them: a nil or EMPTY field does not serialize, which is why
//! the published International Standard carries `abbr: [""]` on its
//! typed stage but NO `abbr` on its type / stage (the gem's `from_hash`
//! restores those as nil — the hash shape is mirrored, not the objects).
//!
//! The renders: `IDF 117:2016`, `IDF/RM 254:2022`, `IDF/CD 123.2:2010`
//! (the `CD2 123` spelling normalizes onto it), `IDF 148-1:2008/COR 1:2009`
//! (the `/COR 1` spelling too), `IDF 146 (all parts)`. The URNs: the
//! base document's `urn:idf:<number>:-<part>:-<subpart>:<year>:iter-<n>:
//! <type>` (the empty type of a published International Standard stays as
//! an empty segment — `urn:idf:117:2016:`), and a supplement's URN is its
//! base's URN plus the layer (`urn:idf:146:2003:amd:1:2023`).

use serde_json::{Map, Value};

use crate::artifact::idf_artifact;
use crate::bound::{capture_str, optional_hash_str};
use crate::error::{Error, Result};

/// The `_type` prefix every idf tag carries (the conformance router's
/// dispatch arm matches on it).
pub const KIND_PREFIX: &str = "pubid:idf:";

/// The publisher every IDF document prints (the gem's
/// `Pubid::Idf::PREFIXES`).
pub const PUBLISHER: &str = "IDF";

/// The single-letter language spellings (`Pubid::Idf::Builder::LANG_CHAR_MAP`).
const LANG_CHAR_MAP: &[(&str, &str)] = &[
    ("R", "ru"),
    ("F", "fr"),
    ("E", "en"),
    ("A", "ar"),
    ("S", "es"),
    ("D", "de"),
];

/// One row of the typed-stage registry (`Components::TypedStage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdfTypedStage {
    /// The registry code (`awiis`, `pubrm`, `published` for the supplements).
    pub code: &'static str,
    /// The stage code (`awi`, `published`); nil for the stages that carry none.
    pub stage_code: Option<&'static str>,
    /// The document type the stage belongs to (`is`, `rm`, `amd`, `cor`).
    pub type_code: &'static str,
    /// The printed abbreviations, longest-first alternatives included
    /// (`DIS`, `FPD`); the published International Standard's is `""`.
    pub abbr: &'static [&'static str],
    /// The stage's name.
    pub name: &'static str,
    /// The harmonized stage codes.
    pub harmonized_stages: &'static [&'static str],
    /// The short abbreviation (the supplements).
    pub short_abbr: Option<&'static str>,
    /// The long abbreviation (the supplements).
    pub long_abbr: Option<&'static str>,
}

impl IdfTypedStage {
    /// `TypedStage#abbreviation`: the long abbreviation, else the short
    /// one, else the first printed abbreviation.
    pub fn abbreviation(&self) -> &'static str {
        self.long_abbr
            .or(self.short_abbr)
            .unwrap_or_else(|| self.abbr.first().copied().unwrap_or(""))
    }
}

/// The typed-stage registry, in `Pubid::Idf.all_typed_stages` order (the
/// identifier classes' constant order: Amendment, Corrigendum,
/// InternationalStandard, ReviewedMethod).
pub const TYPED_STAGES: &[IdfTypedStage] = &[
    IdfTypedStage {
        code: "published",
        stage_code: Some("published"),
        type_code: "amd",
        abbr: &["AMD"],
        name: "Amendment",
        harmonized_stages: &[],
        short_abbr: Some("AMD"),
        long_abbr: Some("AMD"),
    },
    IdfTypedStage {
        code: "published",
        stage_code: Some("published"),
        type_code: "cor",
        abbr: &["COR"],
        name: "Corrigendum",
        harmonized_stages: &[],
        short_abbr: Some("COR"),
        long_abbr: Some("COR"),
    },
    // The International Standard ladder.
    IdfTypedStage {
        code: "pwiis",
        stage_code: Some("pwi"),
        type_code: "is",
        abbr: &["PWI"],
        name: "Proposed Work Item for International Standard",
        harmonized_stages: &[
            "00.00", "00.20", "00.60", "00.92", "00.93", "00.98", "00.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "isnp",
        stage_code: Some("np"),
        type_code: "is",
        abbr: &["NP", "NWIP"],
        name: "New Work Item Proposal for International Standard",
        harmonized_stages: &["10.00", "10.20", "10.60", "10.92", "10.93", "10.98"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "awiis",
        stage_code: Some("awi"),
        type_code: "is",
        abbr: &["AWI"],
        name: "Approved Work Item for International Standard",
        harmonized_stages: &["10.99", "20.00"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "wdis",
        stage_code: Some("wd"),
        type_code: "is",
        abbr: &["WD"],
        name: "Working Draft for International Standard",
        harmonized_stages: &["20.20", "20.60", "20.92", "20.93", "20.98", "20.99"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "cdis",
        stage_code: Some("cd"),
        type_code: "is",
        abbr: &["CD"],
        name: "Committee Draft for International Standard",
        harmonized_stages: &[
            "30.00", "30.20", "30.60", "30.92", "30.93", "30.98", "30.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "fcdis",
        stage_code: Some("fcd"),
        type_code: "is",
        abbr: &["FCD"],
        name: "Final Committee Draft for International Standard",
        harmonized_stages: &[
            "30.00", "30.20", "30.60", "30.92", "30.93", "30.98", "30.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "dis",
        stage_code: Some("dis"),
        type_code: "is",
        abbr: &["DIS", "FPD"],
        name: "Draft International Standard",
        harmonized_stages: &[
            "40.00", "40.20", "40.60", "40.92", "40.93", "40.98", "40.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "fdis",
        stage_code: Some("fdis"),
        type_code: "is",
        abbr: &["FDIS"],
        name: "Final Draft International Standard",
        harmonized_stages: &["50.00", "50.20", "50.60", "50.92", "50.98", "50.99"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "prfis",
        stage_code: Some("prf"),
        type_code: "is",
        abbr: &["PRF", "Fpr"],
        name: "Proof International Standard",
        harmonized_stages: &["60.00"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "is",
        stage_code: Some("published"),
        type_code: "is",
        abbr: &[""],
        name: "International Standard",
        harmonized_stages: &["60.00", "60.60"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "wdr",
        stage_code: Some("wdr"),
        type_code: "is",
        abbr: &["WDR"],
        name: "Proposed for Withdrawal",
        harmonized_stages: &["90.92"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "wda",
        stage_code: Some("wda"),
        type_code: "is",
        abbr: &["WDA"],
        name: "Withdrawal Approved",
        harmonized_stages: &["90.93"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "wdar",
        stage_code: Some("wdar"),
        type_code: "is",
        abbr: &["WDAR"],
        name: "Withdrawal Archived",
        harmonized_stages: &["95.99"],
        short_abbr: None,
        long_abbr: None,
    },
    // The Reviewed Method ladder.
    IdfTypedStage {
        code: "pwirm",
        stage_code: Some("pwi"),
        type_code: "rm",
        abbr: &["PWI RM"],
        name: "Proposed Work Item for Reviewed Method",
        harmonized_stages: &[
            "00.00", "00.20", "00.60", "00.92", "00.93", "00.98", "00.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "nprm",
        stage_code: Some("np"),
        type_code: "rm",
        abbr: &["NP RM"],
        name: "New Work Item Proposal for Reviewed Method",
        harmonized_stages: &["10.00", "10.20", "10.60", "10.92", "10.93", "10.98"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "awirm",
        stage_code: Some("awi"),
        type_code: "rm",
        abbr: &["AWI RM"],
        name: "Approved Work Item for Reviewed Method",
        harmonized_stages: &["10.99", "20.00"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "wdrm",
        stage_code: Some("wd"),
        type_code: "rm",
        abbr: &["WD RM"],
        name: "Working Draft Reviewed Method",
        harmonized_stages: &["20.20", "20.60", "20.92", "20.93", "20.98", "20.99"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "cdrm",
        stage_code: Some("cd"),
        type_code: "rm",
        abbr: &["CD RM"],
        name: "Committee Draft Reviewed Method",
        harmonized_stages: &[
            "30.00", "30.20", "30.60", "30.92", "30.93", "30.98", "30.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "pdrm",
        stage_code: Some("cd"),
        type_code: "rm",
        abbr: &["PDRM"],
        name: "Proposed Draft Reviewed Method",
        harmonized_stages: &[
            "30.00", "30.20", "30.60", "30.92", "30.93", "30.98", "30.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "drm",
        stage_code: None,
        type_code: "rm",
        abbr: &["DRM"],
        name: "Draft Reviewed Method",
        harmonized_stages: &[
            "40.00", "40.20", "40.60", "40.92", "40.93", "40.98", "40.99",
        ],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "fdrm",
        stage_code: None,
        type_code: "rm",
        abbr: &["FDRM"],
        name: "Final Draft Reviewed Method",
        harmonized_stages: &["50.00", "50.20", "50.60", "50.92", "50.98", "50.99"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "prfrm",
        stage_code: Some("prf"),
        type_code: "rm",
        abbr: &["PRF RM"],
        name: "Proof Reviewed Method",
        harmonized_stages: &["50.00", "50.20", "50.60", "50.92", "50.98", "50.99"],
        short_abbr: None,
        long_abbr: None,
    },
    IdfTypedStage {
        code: "pubrm",
        stage_code: Some("published"),
        type_code: "rm",
        abbr: &["RM"],
        name: "Published Reviewed Method",
        harmonized_stages: &["60.00", "60.60"],
        short_abbr: None,
        long_abbr: None,
    },
];

/// `Pubid::Idf.locate_stage`: the first registry row whose abbreviation
/// (either spelling) matches the token, case-insensitively.
pub fn locate_stage(token: &str) -> Option<&'static IdfTypedStage> {
    TYPED_STAGES.iter().find(|stage| {
        stage
            .abbr
            .iter()
            .any(|abbr| abbr.eq_ignore_ascii_case(token))
    })
}

/// The five IDF document classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdfKind {
    /// An International Standard (`IDF 117:2016`, `IDF/CD 190:2023`).
    InternationalStandard,
    /// A Reviewed Method (`IDF/RM 254:2022`, `IDF/PDRM 175:2024`).
    ReviewedMethod,
    /// An amendment to a document (`IDF 146:2003/AMD 1:2023`).
    Amendment,
    /// A corrigendum (`IDF 148-1:2008/COR 1:2009`).
    Corrigendum,
    /// Every part of one document (`IDF 146 (all parts)`).
    AllParts,
}

impl IdfKind {
    /// The class's `_type` tag.
    pub fn type_tag(self) -> &'static str {
        match self {
            IdfKind::InternationalStandard => "pubid:idf:international-standard",
            IdfKind::ReviewedMethod => "pubid:idf:reviewed-method",
            IdfKind::Amendment => "pubid:idf:amendment",
            IdfKind::Corrigendum => "pubid:idf:corrigendum",
            IdfKind::AllParts => "pubid:idf:all-parts",
        }
    }

    /// `Pubid::Idf.locate_type`: the class a typed stage's type code
    /// names.
    fn from_type_code(code: &str) -> Result<Self> {
        match code {
            "is" => Ok(IdfKind::InternationalStandard),
            "rm" => Ok(IdfKind::ReviewedMethod),
            "amd" => Ok(IdfKind::Amendment),
            "cor" => Ok(IdfKind::Corrigendum),
            other => Err(Error::InvalidHash {
                detail: format!("no IDF identifier type for type code {other:?}"),
            }),
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "pubid:idf:international-standard" => Some(IdfKind::InternationalStandard),
            "pubid:idf:reviewed-method" => Some(IdfKind::ReviewedMethod),
            "pubid:idf:amendment" => Some(IdfKind::Amendment),
            "pubid:idf:corrigendum" => Some(IdfKind::Corrigendum),
            "pubid:idf:all-parts" => Some(IdfKind::AllParts),
            _ => None,
        }
    }

    /// Whether the class is a supplement holding a `base`.
    pub fn is_supplement(self) -> bool {
        matches!(self, IdfKind::Amendment | IdfKind::Corrigendum)
    }
}

/// A document language (`Components::Language` as IDF builds it: a code,
/// no printed spelling).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdfLanguage {
    /// The ISO 639 code (`en`, `fr`).
    pub code: String,
}

impl IdfLanguage {
    fn to_hash(&self) -> Value {
        Value::Object(Map::from_iter([("code".into(), self.code.clone().into())]))
    }
}

/// An IDF identifier — one of the five classes; the amendments and
/// corrigenda hold their base document on `base`, the all-parts wrapper
/// holds its members on `identifiers`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdfIdentifier {
    /// The class.
    pub kind: IdfKind,
    /// The typed stage the document is at (`None` on the all-parts wrapper).
    pub typed_stage: Option<&'static IdfTypedStage>,
    /// The publisher body (`IDF`); a supplement carries none (it belongs
    /// to the base).
    pub publisher: Option<String>,
    /// The document number (`117`, `125A`); a supplement's own ordinal.
    pub number: Option<String>,
    /// The dash part (`2` of `124-2`).
    pub part: Option<String>,
    /// The dash subpart (`3` of `124-2-3`).
    pub subpart: Option<String>,
    /// The stage iteration digit (`2` of `CD2 123` / `123.2`).
    pub stage_iteration: Option<String>,
    /// The publication date (the year, optionally the month).
    pub date: Option<(String, Option<String>)>,
    /// The document languages.
    pub languages: Vec<IdfLanguage>,
    /// The amended / corrected document.
    pub base: Option<Box<IdfIdentifier>>,
    /// The all-parts members (one after a parse; the wrapper's identity is
    /// the first member without its parts and edition).
    pub identifiers: Vec<IdfIdentifier>,
}

/// A normalized bound map: the span-wrapped capture leaves scalarized,
/// the null-valued members dropped, a top-level capture array folded.
type Tree = Map<String, Value>;

impl IdfIdentifier {
    /// The artifact entry the grammar exposes.
    pub const ENTRY: &'static str = "identifier";

    /// Parse an input through the vendored artifact.
    pub fn parse(input: &str) -> Result<Self> {
        let artifact = idf_artifact()?;
        let bound = artifact.parse_and_bind(Self::ENTRY, input)?;
        Self::build(&bound)
    }

    /// Build the identifier off a bound hash (`Pubid::Idf::Builder#build`).
    pub fn build(bound: &Value) -> Result<Self> {
        Self::build_tree(bound_tree(bound))
    }

    /// The builder over a normalized flat capture map.
    fn build_tree(mut tree: Tree) -> Result<Self> {
        // `Builder#split_supplement_base`: the supplement layer keeps the
        // canonical captures; its base portion arrives under `base_*`
        // names (and the shared publisher belongs to the base).
        let base_keys: [(&str, &str); 4] = [
            ("base_number_with_part", "number_with_part"),
            ("base_date", "date"),
            ("base_type_with_stage", "type_with_stage"),
            ("base_stage_iteration", "stage_iteration"),
        ];
        if base_keys.iter().any(|(bound, _)| tree.contains_key(*bound)) {
            let mut base = Tree::new();
            for (bound_key, tree_key) in base_keys {
                if let Some(value) = tree.remove(bound_key) {
                    base.insert(tree_key.to_string(), value);
                }
            }
            if let Some(publisher) = tree.remove("publisher") {
                base.insert("publisher".to_string(), publisher);
            }
            tree.insert("base".to_string(), Value::Object(base));
        }

        // The empty type token is the published International Standard
        // (the artifact omits the key when no stage is spelled).
        let token = tree
            .get("type_with_stage")
            .and_then(capture_str)
            .unwrap_or_default();
        let typed_stage = cast_stage_token(token)?;
        let kind = IdfKind::from_type_code(typed_stage.type_code)?;
        let all_parts = tree.remove("all_parts").is_some();

        let text = |key: &str| tree.get(key).and_then(capture_str);
        let mut id = Self {
            kind,
            typed_stage: Some(typed_stage),
            publisher: text("publisher").map(str::to_string),
            number: None,
            part: None,
            subpart: None,
            stage_iteration: text("stage_iteration").map(str::to_string),
            date: text("date").map(cast_date).transpose()?,
            languages: text("languages").map(cast_languages).unwrap_or_default(),
            base: None,
            identifiers: Vec::new(),
        };
        // `cast(:number_with_part)`: the dashes split number / part /
        // subpart (a third dash joins back into the subpart).
        if let Some(number_with_part) = text("number_with_part") {
            let mut parts = number_with_part.split('-');
            id.number = Some(parts.next().unwrap_or_default().to_string());
            id.part = parts.next().map(str::to_string);
            let rest: Vec<&str> = parts.collect();
            id.subpart = (!rest.is_empty()).then(|| rest.join("-"));
        }
        if let Some(Value::Object(base)) = tree.get("base") {
            id.base = Some(Box::new(Self::build_tree(base.clone())?));
        }

        // A supplement-class token with no base (`IDF/COR 146` — the
        // plain-publisher path accepts the `COR`/`AMD` stage tokens) has
        // no identity the reference can render: its renderer prefixes the
        // base's spelling (`base.to_s`) and raises on the nil base, so
        // the reference rejects the input. Reject it here too (pubid-rs#86).
        if id.kind.is_supplement() && id.base.is_none() {
            return Err(Error::InvalidHash {
                detail: "a supplement-class identifier needs a base document".to_string(),
            });
        }

        // "(all parts)" names every part of the document: the wrapper
        // holds the document (its identity drops the parts and the edition).
        if all_parts {
            return Ok(Self::to_all_parts(id));
        }
        Ok(id)
    }

    /// `Identifier#to_all_parts`: the all-parts wrapper over this document.
    pub fn to_all_parts(document: IdfIdentifier) -> Self {
        Self {
            kind: IdfKind::AllParts,
            typed_stage: None,
            publisher: None,
            number: None,
            part: None,
            subpart: None,
            stage_iteration: None,
            date: None,
            languages: Vec::new(),
            base: None,
            identifiers: vec![document],
        }
    }

    /// `AllParts#identity`: the first member without its parts and its
    /// edition keys (the date) — a stripped copy, the document the
    /// wrapper names (the member itself keeps its part and its date).
    fn identity(&self) -> Option<IdfIdentifier> {
        let mut document = self.identifiers.first()?.clone();
        document.part = None;
        document.subpart = None;
        document.date = None;
        Some(document)
    }

    /// Build from a canonical hash (`_type`-tagged attribute record).
    pub fn from_hash(hash: &Value) -> Result<Self> {
        let tag = hash
            .get("_type")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidHash {
                detail: "missing _type".to_string(),
            })?;
        let kind = IdfKind::from_tag(tag).ok_or_else(|| Error::InvalidHash {
            detail: format!("_type is not an idf class: {tag:?}"),
        })?;
        if kind == IdfKind::AllParts {
            let members = match hash.get("identifiers") {
                Some(Value::Array(items)) => items
                    .iter()
                    .map(Self::from_hash)
                    .collect::<Result<Vec<_>>>()?,
                _ => {
                    return Err(Error::InvalidHash {
                        detail: "an all-parts record carries no identifiers".to_string(),
                    })
                }
            };
            return Ok(Self {
                kind,
                typed_stage: None,
                publisher: None,
                number: None,
                part: None,
                subpart: None,
                stage_iteration: None,
                date: None,
                languages: Vec::new(),
                base: None,
                identifiers: members,
            });
        }

        // The typed stage comes back off the serialized component: the
        // registry row whose code / type_code / stage_code / abbr agree.
        let typed_stage = hash
            .get("typed_stage")
            .map(typed_stage_from_hash)
            .transpose()?
            .flatten();
        let kind = match typed_stage {
            Some(stage) => IdfKind::from_type_code(stage.type_code)?,
            None => kind,
        };

        // The date: the flat `year` scalar (the canonical flattening) or
        // the nested `date` record.
        let date = match (
            optional_hash_str(hash, "year"),
            hash.get("date").filter(|date| !date.is_null()),
        ) {
            (Some(year), _) => Some((year.to_string(), None)),
            (None, Some(date)) => Some((
                optional_hash_str(date, "year")
                    .unwrap_or_default()
                    .to_string(),
                optional_hash_str(date, "month").map(str::to_string),
            )),
            (None, None) => None,
        };
        let languages = match hash.get("languages") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|language| {
                    language
                        .get("code")
                        .and_then(Value::as_str)
                        .map(|code| IdfLanguage {
                            code: code.to_string(),
                        })
                        .ok_or_else(|| Error::InvalidHash {
                            detail: "a language entry has no code".to_string(),
                        })
                })
                .collect::<Result<Vec<_>>>()?,
            Some(_) => {
                return Err(Error::InvalidHash {
                    detail: "languages is not an array".to_string(),
                })
            }
        };
        let base = match hash.get("base") {
            None | Some(Value::Null) => None,
            Some(base) => Some(Box::new(Self::from_hash(base)?)),
        };
        Ok(Self {
            kind,
            typed_stage,
            publisher: hash
                .get("publisher")
                .and_then(|publisher| publisher.get("body"))
                .and_then(Value::as_str)
                .map(str::to_string),
            number: optional_hash_str(hash, "number").map(str::to_string),
            part: optional_hash_str(hash, "part").map(str::to_string),
            subpart: optional_hash_str(hash, "subpart").map(str::to_string),
            stage_iteration: optional_hash_str(hash, "stage_iteration").map(str::to_string),
            date,
            languages,
            base,
            identifiers: Vec::new(),
        })
    }

    /// The canonical hash: the components serialize as the reference
    /// serializes them — a nil or EMPTY field drops (`abbr: ""` on the
    /// published International Standard's type and stage, a nil stage
    /// code on `DRM` / `FDRM`, an empty harmonized-stages list).
    pub fn to_hash(&self) -> Value {
        let mut object = Map::new();
        object.insert("_type".into(), self.kind.type_tag().into());
        if self.kind == IdfKind::AllParts {
            object.insert(
                "identifiers".into(),
                Value::Array(self.identifiers.iter().map(|id| id.to_hash()).collect()),
            );
            return Value::Object(object);
        }
        if let Some(number) = &self.number {
            object.insert("number".into(), number.clone().into());
        }
        if let Some(part) = &self.part {
            object.insert("part".into(), part.clone().into());
        }
        if let Some(subpart) = &self.subpart {
            object.insert("subpart".into(), subpart.clone().into());
        }
        if let Some(iteration) = &self.stage_iteration {
            object.insert("stage_iteration".into(), iteration.clone().into());
        }
        // The date flattens to the `year` scalar when it carries only the
        // year (the canonical flattening, pubid#360).
        if let Some((year, month)) = &self.date {
            match month {
                None => {
                    object.insert("year".into(), year.clone().into());
                }
                Some(month) => {
                    object.insert(
                        "date".into(),
                        Value::Object(Map::from_iter([
                            ("year".into(), year.clone().into()),
                            ("month".into(), month.clone().into()),
                        ])),
                    );
                }
            }
        }
        if !self.languages.is_empty() {
            object.insert(
                "languages".into(),
                Value::Array(self.languages.iter().map(IdfLanguage::to_hash).collect()),
            );
        }
        if let Some(publisher) = &self.publisher {
            object.insert(
                "publisher".into(),
                Value::Object(Map::from_iter([("body".into(), publisher.clone().into())])),
            );
        }
        if let Some(stage) = self.typed_stage {
            // `TypedStage#to_type`: the name, the abbreviation, the type code.
            let mut type_ = Map::new();
            put_non_empty(&mut type_, "name", stage.name);
            put_non_empty(&mut type_, "abbr", stage.abbreviation());
            put_non_empty(&mut type_, "type_code", stage.type_code);
            object.insert("type".into(), Value::Object(type_));

            // `TypedStage#to_stage`: the name, the stage code, the
            // harmonized stages, the abbreviation.
            let mut stage_component = Map::new();
            put_non_empty(&mut stage_component, "name", stage.name);
            if let Some(stage_code) = stage.stage_code {
                put_non_empty(&mut stage_component, "stage_code", stage_code);
            }
            if !stage.harmonized_stages.is_empty() {
                stage_component.insert(
                    "harmonized_stages".into(),
                    Value::Array(
                        stage
                            .harmonized_stages
                            .iter()
                            .map(|code| (*code).into())
                            .collect(),
                    ),
                );
            }
            put_non_empty(&mut stage_component, "abbr", stage.abbreviation());
            object.insert("stage".into(), Value::Object(stage_component));

            // The typed stage itself, every registry field.
            let mut typed_stage = Map::new();
            put_non_empty(&mut typed_stage, "name", stage.name);
            put_non_empty(&mut typed_stage, "code", stage.code);
            put_non_empty(&mut typed_stage, "type_code", stage.type_code);
            if let Some(stage_code) = stage.stage_code {
                put_non_empty(&mut typed_stage, "stage_code", stage_code);
            }
            typed_stage.insert(
                "abbr".into(),
                Value::Array(stage.abbr.iter().map(|abbr| (*abbr).into()).collect()),
            );
            if !stage.harmonized_stages.is_empty() {
                typed_stage.insert(
                    "harmonized_stages".into(),
                    Value::Array(
                        stage
                            .harmonized_stages
                            .iter()
                            .map(|code| (*code).into())
                            .collect(),
                    ),
                );
            }
            if let Some(short_abbr) = stage.short_abbr {
                put_non_empty(&mut typed_stage, "short_abbr", short_abbr);
            }
            if let Some(long_abbr) = stage.long_abbr {
                put_non_empty(&mut typed_stage, "long_abbr", long_abbr);
            }
            object.insert("typed_stage".into(), Value::Object(typed_stage));
        }
        if let Some(base) = &self.base {
            object.insert("base".into(), base.to_hash());
        }
        Value::Object(object)
    }

    /// The canonical human representation (`Pubid::Idf::Renderer`).
    pub fn to_human(&self) -> String {
        match self.kind {
            IdfKind::AllParts => {
                let Some(identity) = self.identity() else {
                    return String::new();
                };
                format!("{} (all parts)", identity.to_human())
            }
            IdfKind::Amendment | IdfKind::Corrigendum => {
                // The supplement layer: the base, then "/TYPE number
                // [.iteration][:year]" and the language tail.
                let mut result = self
                    .base
                    .as_deref()
                    .map(IdfIdentifier::to_human)
                    .unwrap_or_default();
                result.push('/');
                result.push_str(self.abbreviation());
                result.push(' ');
                if let Some(number) = &self.number {
                    result.push_str(number);
                }
                if let Some(iteration) = &self.stage_iteration {
                    result.push_str(&format!(".{iteration}"));
                }
                if let Some(date) = &self.date {
                    result.push_str(&format!(":{}", render_date(date)));
                }
                result.push_str(&self.language_portion());
                result
            }
            IdfKind::InternationalStandard | IdfKind::ReviewedMethod => {
                let mut result = self.publisher_portion();
                result.push_str(&self.number_portion());
                result
            }
        }
    }

    /// `Identifier#publisher_portion`: the publisher body, then
    /// `/<abbreviation>` when the typed stage prints one.
    fn publisher_portion(&self) -> String {
        let mut result = self.publisher.clone().unwrap_or_default();
        let abbreviation = self.abbreviation();
        if !abbreviation.is_empty() {
            result.push_str(&format!("/{abbreviation}"));
        }
        result
    }

    /// `Identifier#number_portion`: the number, the part, the subpart, the
    /// stage iteration, the date and the languages.
    fn number_portion(&self) -> String {
        let mut result = String::new();
        if let Some(number) = &self.number {
            result.push_str(&format!(" {number}"));
        }
        if let Some(part) = &self.part {
            result.push_str(&format!("-{part}"));
        }
        if let Some(subpart) = &self.subpart {
            result.push_str(&format!("-{subpart}"));
        }
        if let Some(iteration) = &self.stage_iteration {
            result.push_str(&format!(".{iteration}"));
        }
        if let Some(date) = &self.date {
            result.push_str(&format!(":{}", render_date(date)));
        }
        result.push_str(&self.language_portion());
        result
    }

    /// `Identifier#language_portion`: the codes, comma-joined (IDF builds
    /// its languages without a printed spelling, so the code prints).
    fn language_portion(&self) -> String {
        if self.languages.is_empty() {
            return String::new();
        }
        let codes = self
            .languages
            .iter()
            .map(|language| language.code.as_str())
            .collect::<Vec<_>>()
            .join(",");
        format!("({codes})")
    }

    /// The typed stage's printed abbreviation (`""` for the published
    /// International Standard, which prints no `/TYPE`).
    fn abbreviation(&self) -> &'static str {
        self.typed_stage
            .map(IdfTypedStage::abbreviation)
            .unwrap_or("")
    }

    /// The `urn:idf:…` URN (`Pubid::Idf::UrnGenerator`).
    pub fn to_urn(&self) -> String {
        // The all-parts wrapper keeps the document URN (GB and IDF mark
        // no series in the URN).
        if self.kind == IdfKind::AllParts {
            return self
                .identity()
                .map(|identity| identity.to_urn())
                .unwrap_or_default();
        }
        if self.kind.is_supplement() {
            let Some(base) = &self.base else {
                return "urn:idf".to_string();
            };
            // The base's URN (its trailing empty fields dropped), then the
            // supplement's type, ordinal, iteration, year, then the languages.
            let mut parts = vec![
                base.to_urn().trim_end_matches(':').to_string(),
                self.abbreviation().to_lowercase().replace(' ', ""),
                self.number.clone().unwrap_or_default(),
            ];
            if let Some(iteration) = &self.stage_iteration {
                parts.push(format!("iter-{iteration}"));
            }
            if let Some((year, _)) = &self.date {
                parts.push(year.clone());
            }
            if !self.languages.is_empty() {
                parts.push(
                    self.languages
                        .iter()
                        .map(|language| language.code.as_str())
                        .collect::<Vec<_>>()
                        .join(","),
                );
            }
            return parts.join(":");
        }
        let mut parts = vec!["urn".to_string(), "idf".to_string()];
        if let Some(number) = &self.number {
            parts.push(number.clone());
        }
        if let Some(part) = &self.part {
            parts.push(format!("-{part}"));
        }
        if let Some(subpart) = &self.subpart {
            parts.push(format!("-{subpart}"));
        }
        if let Some((year, _)) = &self.date {
            parts.push(year.clone());
        }
        if let Some(iteration) = &self.stage_iteration {
            parts.push(format!("iter-{iteration}"));
        }
        // A URN carries no spaces ("AWI RM" -> "awirm"); the published
        // International Standard's empty type stays an empty segment.
        parts.push(self.abbreviation().to_lowercase().replace(' ', ""));
        if !self.languages.is_empty() {
            parts.push(
                self.languages
                    .iter()
                    .map(|language| language.code.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        parts.join(":")
    }
}

/// `Date#render`: `2008` / `2008-05` (the month pads to two digits).
fn render_date((year, month): &(String, Option<String>)) -> String {
    match month {
        Some(month) => format!("{year}-{month:0>2}"),
        None => year.clone(),
    }
}

fn put_non_empty(object: &mut Map<String, Value>, key: &str, value: &str) {
    if !value.is_empty() {
        object.insert(key.to_string(), value.into());
    }
}

/// `Builder#cast(:type_with_stage)`: a token ending in digits carries the
/// iteration inline (`CD2`); the registry is looked up by the rest.
fn cast_stage_token(token: &str) -> Result<&'static IdfTypedStage> {
    let iteration = token
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_digit())
        .last()
        .map(|(index, _)| &token[index..]);
    let stage_token = match iteration {
        Some(digits) => token.replacen(digits, "", 1),
        None => token.to_string(),
    };
    locate_stage(&stage_token).ok_or_else(|| Error::InvalidHash {
        detail: format!("Unknown type abbreviation: '{stage_token}'"),
    })
}

/// `Builder#cast(:date)`: `YYYY` or `YYYY-MM`; anything else is refused.
fn cast_date(text: &str) -> Result<(String, Option<String>)> {
    let parts: Vec<&str> = text.split('-').collect();
    let valid = matches!(parts.as_slice(), [year] if year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()))
        || matches!(parts.as_slice(), [year, month]
            if year.len() == 4 && month.len() == 2
                && year.bytes().chain(month.bytes()).all(|b| b.is_ascii_digit()));
    if !valid {
        return Err(Error::InvalidHash {
            detail: format!("Invalid date format: {text:?}"),
        });
    }
    Ok((
        parts[0].to_string(),
        parts.get(1).map(|month| (*month).to_string()),
    ))
}

/// `Builder#cast(:languages)`: the `(E/F)` spellings split on `/` or `,`
/// and a single letter maps through the table.
fn cast_languages(text: &str) -> Vec<IdfLanguage> {
    text.split(['/', ','])
        .map(|token| token.trim())
        .filter(|token| !token.is_empty())
        .map(|token| {
            let code = if token.chars().count() == 1 {
                LANG_CHAR_MAP
                    .iter()
                    .find(|(letter, _)| *letter == token)
                    .map(|(_, code)| (*code).to_string())
                    .unwrap_or_else(|| token.to_string())
            } else {
                token.to_string()
            };
            IdfLanguage { code }
        })
        .collect()
}

/// The typed stage off its serialized component: the registry row whose
/// code and type code agree (the abbreviation list is the tie-breaker).
fn typed_stage_from_hash(value: &Value) -> Result<Option<&'static IdfTypedStage>> {
    if !value.is_object() {
        return Err(Error::InvalidHash {
            detail: "typed_stage is not a mapping".to_string(),
        });
    }
    let code = optional_hash_str(value, "code").unwrap_or_default();
    let type_code = optional_hash_str(value, "type_code").unwrap_or_default();
    let stage_code = optional_hash_str(value, "stage_code");
    let abbr: Vec<&str> = value
        .get("abbr")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    Ok(TYPED_STAGES.iter().find(|stage| {
        stage.code == code
            && stage.type_code == type_code
            && stage.stage_code == stage_code
            && stage.abbr == abbr.as_slice()
    }))
}

/// The artifact's bound map → the builder tree (the span-wrapped capture
/// leaves scalarized, a top-level capture array folded, the null-valued
/// members dropped).
fn bound_tree(bound: &Value) -> Tree {
    let normalized = normalize_shape(bound);
    let folded = match normalized {
        Value::Array(items) => {
            let mut merged = Tree::new();
            for item in items {
                if let Value::Object(object) = item {
                    for (key, value) in object {
                        merged.insert(key, value);
                    }
                }
            }
            Value::Object(merged)
        }
        other => other,
    };
    drop_nulls(&folded).as_object().cloned().unwrap_or_default()
}

/// The span-wrapped capture leaves scalarize (`{value, offset, …}` → the
/// captured text).
fn normalize_shape(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(normalize_shape).collect()),
        Value::Object(object) => {
            let is_leaf =
                object.get("offset").is_some() && object.get("value").is_some_and(Value::is_string);
            if is_leaf {
                return object["value"].clone();
            }
            let mut out = Tree::new();
            for (key, value) in object {
                out.insert(key.clone(), normalize_shape(value));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// The null-valued members drop.
fn drop_nulls(node: &Value) -> Value {
    match node {
        Value::Array(items) => Value::Array(items.iter().map(drop_nulls).collect()),
        Value::Object(object) => {
            let mut out = Tree::new();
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

#[cfg(test)]
mod tests {
    use super::{IdfIdentifier, IdfKind};
    use serde_json::json;

    fn parse(input: &str) -> IdfIdentifier {
        IdfIdentifier::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
    }

    #[test]
    fn the_published_international_standard() {
        let dated = parse("IDF 117:2016");
        assert_eq!(dated.kind, IdfKind::InternationalStandard);
        assert_eq!(
            dated.to_hash(),
            json!({
                "_type": "pubid:idf:international-standard",
                "number": "117",
                "year": "2016",
                "publisher": {"body": "IDF"},
                "type": {"name": "International Standard", "type_code": "is"},
                "stage": {"name": "International Standard", "stage_code": "published",
                          "harmonized_stages": ["60.00", "60.60"]},
                "typed_stage": {"name": "International Standard", "code": "is", "type_code": "is",
                                "stage_code": "published", "abbr": [""],
                                "harmonized_stages": ["60.00", "60.60"]},
            })
        );
        assert_eq!(dated.to_human(), "IDF 117:2016");
        assert_eq!(dated.to_urn(), "urn:idf:117:2016:");
        // Undated, lettered, with parts.
        let undated = parse("IDF 172");
        assert!(undated.date.is_none());
        assert_eq!(undated.to_urn(), "urn:idf:172:");
        assert_eq!(parse("IDF 125A:1988").to_urn(), "urn:idf:125A:1988:");
        let parts = parse("IDF 124-2-3:2005");
        assert_eq!(
            (
                parts.number.as_deref(),
                parts.part.as_deref(),
                parts.subpart.as_deref()
            ),
            (Some("124"), Some("2"), Some("3"))
        );
        assert_eq!(parts.to_urn(), "urn:idf:124:-2:-3:2005:");
        assert_eq!(parts.to_human(), "IDF 124-2-3:2005");
    }

    #[test]
    fn the_languages_and_the_stage_iteration() {
        let langs = parse("IDF 146:2003(E/F)");
        assert_eq!(langs.languages.len(), 2);
        assert_eq!(
            langs.to_hash()["languages"],
            json!([{"code": "en"}, {"code": "fr"}])
        );
        assert_eq!(langs.to_human(), "IDF 146:2003(en,fr)");
        assert_eq!(langs.to_urn(), "urn:idf:146:2003::en,fr");
        assert_eq!(parse("IDF 146:2003(en,fr)"), langs);

        let iter = parse("IDF 123.2:2010");
        assert_eq!(iter.stage_iteration.as_deref(), Some("2"));
        assert_eq!(iter.to_hash()["stage_iteration"], "2");
        assert_eq!(iter.to_human(), "IDF 123.2:2010");
        assert_eq!(iter.to_urn(), "urn:idf:123:2010:iter-2:");
    }

    #[test]
    fn the_draft_ladders_normalize_onto_the_slash_face() {
        for (input, canonical, urn) in [
            (
                "IDF/AWI 280:2023",
                "IDF/AWI 280:2023",
                "urn:idf:280:2023:awi",
            ),
            ("IDF/NP 180:2021", "IDF/NP 180:2021", "urn:idf:180:2021:np"),
            ("IDF/CD 190:2023", "IDF/CD 190:2023", "urn:idf:190:2023:cd"),
            (
                "IDF/DIS 145:2023",
                "IDF/DIS 145:2023",
                "urn:idf:145:2023:dis",
            ),
            ("IDF/WDR 50:2020", "IDF/WDR 50:2020", "urn:idf:50:2020:wdr"),
            ("IDF/RM 180:2018", "IDF/RM 180:2018", "urn:idf:180:2018:rm"),
            (
                "IDF/DRM 155:2023",
                "IDF/DRM 155:2023",
                "urn:idf:155:2023:drm",
            ),
            (
                "IDF/WD RM 205:2023",
                "IDF/WD RM 205:2023",
                "urn:idf:205:2023:wdrm",
            ),
        ] {
            let id = parse(input);
            assert_eq!(id.to_human(), canonical, "{input}");
            assert_eq!(id.to_urn(), urn, "{input}");
        }
        // The space-separated spellings are normalizing aliases.
        for (alias, canonical) in [
            ("IDF AWI 280:2023", "IDF/AWI 280:2023"),
            ("IDF NWIP 180:2021", "IDF/NP 180:2021"),
            ("IDF FPD 145:2023", "IDF/DIS 145:2023"),
            ("IDF RM 254:2022", "IDF/RM 254:2022"),
            ("IDF CD2 123:2010", "IDF/CD 123.2:2010"),
        ] {
            assert_eq!(parse(alias).to_human(), canonical, "{alias}");
        }
        // The typed stage's abbreviated type: the draft stages carry
        // their abbreviation on the type and stage; DRM has no stage code.
        let cd = parse("IDF/CD 190:2023");
        assert_eq!(
            cd.to_hash()["type"],
            json!({"name": "Committee Draft for International Standard", "abbr": "CD", "type_code": "is"})
        );
        assert_eq!(cd.to_hash()["stage"]["abbr"], "CD");
        let drm = parse("IDF/DRM 155:2023");
        assert!(drm.to_hash()["stage"].get("stage_code").is_none());
        assert_eq!(drm.to_hash()["typed_stage"]["abbr"], json!(["DRM"]));
        // An undated draft and the iteration on the draft face.
        let wd = parse("IDF/WD 244");
        assert_eq!(wd.to_urn(), "urn:idf:244:wd");
        assert_eq!(parse("IDF/CD 123.2").to_urn(), "urn:idf:123:iter-2:cd");
    }

    #[test]
    fn the_supplements_ride_on_their_base() {
        let amd = parse("IDF 146:2003/AMD 1:2023");
        assert_eq!(amd.kind, IdfKind::Amendment);
        assert_eq!(amd.number.as_deref(), Some("1"));
        assert_eq!(amd.date.as_ref().map(|(y, _)| y.as_str()), Some("2023"));
        assert!(amd.publisher.is_none());
        let base = amd.base.as_deref().expect("base");
        assert_eq!(base.kind, IdfKind::InternationalStandard);
        assert_eq!(base.number.as_deref(), Some("146"));
        assert_eq!(base.publisher.as_deref(), Some("IDF"));
        assert_eq!(amd.to_human(), "IDF 146:2003/AMD 1:2023");
        assert_eq!(amd.to_urn(), "urn:idf:146:2003:amd:1:2023");
        assert_eq!(amd.to_hash()["typed_stage"]["abbr"], json!(["AMD"]));
        assert_eq!(
            amd.to_hash()["type"],
            json!({"name": "Amendment", "abbr": "AMD", "type_code": "amd"})
        );
        // The normalizing aliases.
        assert_eq!(
            parse("IDF 146:2003 / AMD 1:2023").to_human(),
            "IDF 146:2003/AMD 1:2023"
        );
        assert_eq!(
            parse("IDF 140-1:2007 / AMD1:2012").to_human(),
            "IDF 140-1:2007/AMD 1:2012"
        );
        // The iteration and the language tail on a supplement.
        let iter = parse("IDF 146:2003/AMD 1.2:2023");
        assert_eq!(iter.stage_iteration.as_deref(), Some("2"));
        assert_eq!(iter.to_urn(), "urn:idf:146:2003:amd:1:iter-2:2023");
        let lang = parse("IDF 146:2003/AMD 1:2023(en)");
        assert_eq!(lang.languages.len(), 1);
        assert_eq!(lang.to_urn(), "urn:idf:146:2003:amd:1:2023:en");
        // A corrigendum over a part, and an amendment over a Reviewed Method.
        let cor = parse("IDF 148-1:2008/COR 1:2009");
        assert_eq!(cor.kind, IdfKind::Corrigendum);
        assert_eq!(cor.to_urn(), "urn:idf:148:-1:2008:cor:1:2009");
        assert_eq!(
            parse("IDF 148-1:2008 / COR 1:2009").to_human(),
            "IDF 148-1:2008/COR 1:2009"
        );
        let rm_amd = parse("IDF RM 254:2022/AMD 1:2023");
        assert_eq!(rm_amd.to_human(), "IDF/RM 254:2022/AMD 1:2023");
        assert_eq!(rm_amd.to_urn(), "urn:idf:254:2022:rm:amd:1:2023");
        // An undated supplement.
        let undated = parse("IDF 125:1988/AMD 1");
        assert!(undated.date.is_none());
        assert_eq!(undated.to_human(), "IDF 125:1988/AMD 1");
        assert_eq!(undated.to_urn(), "urn:idf:125:1988:amd:1");
    }

    #[test]
    fn the_all_parts_wrapper_keeps_the_document_urn() {
        let all = parse("IDF 146 (all parts)");
        assert_eq!(all.kind, IdfKind::AllParts);
        assert_eq!(
            all.to_hash(),
            json!({
                "_type": "pubid:idf:all-parts",
                "identifiers": [{
                    "_type": "pubid:idf:international-standard",
                    "number": "146",
                    "publisher": {"body": "IDF"},
                    "type": {"name": "International Standard", "type_code": "is"},
                    "stage": {"name": "International Standard", "stage_code": "published",
                              "harmonized_stages": ["60.00", "60.60"]},
                    "typed_stage": {"name": "International Standard", "code": "is", "type_code": "is",
                                    "stage_code": "published", "abbr": [""],
                                    "harmonized_stages": ["60.00", "60.60"]},
                }],
            })
        );
        assert_eq!(all.to_human(), "IDF 146 (all parts)");
        assert_eq!(all.to_urn(), "urn:idf:146:");
        // A dated, parted member names the document: the parts and the
        // edition drop from the identity.
        let dated = parse("IDF 148-1:2008 (all parts)");
        assert_eq!(dated.to_human(), "IDF 148 (all parts)");
        assert_eq!(dated.to_urn(), "urn:idf:148:");
    }

    #[test]
    fn round_trips_through_the_hash() {
        for input in [
            "IDF 117:2016",
            "IDF 172",
            "IDF 124-2-3:2005",
            "IDF 146:2003(en,fr)",
            "IDF 123.2:2010",
            "IDF/CD 123.2:2010",
            "IDF/DRM 155:2023",
            "IDF/RM 233-1:2017",
            "IDF 146:2003/AMD 1.2:2023",
            "IDF 148-1:2008/COR 1:2009",
            "IDF 146 (all parts)",
        ] {
            let id = parse(input);
            let rebuilt = IdfIdentifier::from_hash(&id.to_hash()).expect(input);
            assert_eq!(rebuilt, id, "{input}");
            assert_eq!(rebuilt.to_hash(), id.to_hash(), "{input}");
            assert_eq!(rebuilt.to_human(), id.to_human(), "{input}");
            assert_eq!(rebuilt.to_urn(), id.to_urn(), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_gem_rejects() {
        for input in [
            "IDF 123:",
            "IDF 123:20",
            "IDF 146:2003/AMD:2023",
            "IDF 146:2003/",
            "IDF",
            "IDF/XYZ 123:2010",
            "123:2010",
            "IDF/E/F 146:2003",
            "IEC 146:2003",
        ] {
            assert!(
                IdfIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
    }

    #[test]
    fn a_supplement_with_no_base_is_rejected() {
        // The corrigendum shorthand names no base document, so the
        // reference cannot render it (`Pubid::Idf.parse` rejects it,
        // pubid-rs#86) — and the accepted identity would drop the
        // publisher and fail to re-parse.
        for input in ["IDF/COR 146", "IDF/COR 146 (all parts)"] {
            assert!(
                IdfIdentifier::parse(input).is_err(),
                "{input} unexpectedly parsed"
            );
        }
        // The same wrapper over a real document still parses.
        assert_eq!(
            IdfIdentifier::parse("IDF 146 (all parts)")
                .expect("parse")
                .to_human(),
            "IDF 146 (all parts)"
        );
    }
}
