# pubid-rs

Rust implementation of PubID: resolution, normalization and canonical
hashes for standards identifiers, running on the same engine as the
rest of the fleet. Parsers are **baked PARG artifacts** (checksummed
JSON envelopes from [pubid-grammar]) consumed through
[parsanol-rs](https://crates.io/crates/parsanol) — no grammar code
lives here, and a corrupt or tampered artifact refuses to load.

[pubid-grammar]: https://github.com/pubid/pubid-grammar

## Scope

This repository is the **pubid-rs track**: engine-backed flavors
growing toward fleet parity with the Ruby pubid gem and pubid-ts. The
bootstrap wave stood up the pipeline end to end with the smallest
flavor; wave 2 ported the small render-layer flavors onto that
pattern; later waves port the mid fleet and the hard core until the
corpus runs fleet-wide.

- `pubid` (the published crate, `crates/pubid-core`) — artifact loading
  (embedded, checksum-verified), flavor semantics (canonical hash /
  human / URN), the conformance checker, the resolver (the attested
  publisher-URL mapping), the schema-driven materialization boundary
  (`materialize_from_schema`), plus two feature-gated binaries: the
  `pubid` CLI (`cli`, the default feature — `pubid parse`, `pubid urn`,
  `pubid detect`, `pubid resolve`, `flavors`, `smoke`) and the
  Model Context Protocol server (`mcp` — the six tools `pubid_parse`,
  `pubid_urn`, `pubid_detect`, `pubid_resolve`, `pubid_flavors`,
  `pubid_validate` over the official Rust MCP SDK, stdio first). One
  crate on crates.io (pubid/pubid-rs#49): `cargo add pubid` is the
  library, `cargo install pubid` the CLI, `cargo install pubid
  --features mcp` also the `pubid-mcp` server.
- `conformance` — the pubid-testsuite runner: load a flavor's corpus,
  parse → render → compare, report the measured counts, gate on clean
  flavors only. `--all` runs every ported flavor. `--examples` emits
  the corpus-fed example set (the JSON the wasm bundle embeds).
- `pubid-wasm` — the WebAssembly target: the `pubid` flavor layer
  compiled to wasm for the pubid.github.io playground.
- `worker-resolver` — the resolution service: the same contract over
  HTTP, deployable to Cloudflare Workers (self-deployable, the
  relaton-api-js pattern).

## The CLI (crates/pubid-core, the `pubid` binary)

```
cargo install pubid                # installs the `pubid` binary
```

```
pubid parse "RFC 9110"            # the typed report (hash, human, urn)
pubid parse "10.1000/182" --flavor doi --json
pubid urn "IHO B-12 2.0.3"        # the URN / MRN form
pubid detect "S-411 1.2.1"        # the ported flavors that accept it
pubid resolve "RFC 9110"          # the canonical publisher URL
pubid resolve "RFC 9110" --json   # url + alternates + doi + source
pubid flavors                     # the ported flavor list
pubid smoke                       # vendored artifacts + slices, green?
```

Without `--flavor`, detection picks the flavor: the grammars decide
acceptance, and the leading-token rule orders the hits (a flavor whose
grammar anchors on the input's designator — `RFC` → ietf,
`XEP` → xsf, `ISBN` → isbn — outranks incidental generic parses; the
`detect` command still lists every accepting flavor honestly). An
input several flavors genuinely own (the IHO/WMO shared S-numbers,
say) needs `--flavor`.

A parse resolves the input to its **canonical identity**: the typed
hash and the URN are those of the canonical render re-parsed through
the same flavor, so every spelling of one document yields one typed
record and one URN. The re-parse is skipped when the input already is
the canonical render, and when the render does not re-parse the raw
parse stands. (`API Bull 97:2013` — whose raw parse binds a `year`
facet — resolves to `API BULL 97-2013`, whose identity carries
`part 2013`: the same document, the same record.)

Exit codes mirror the wasm verdict classes:

| code | class | meaning |
| ---: | ----- | ------- |
| 0 | parse_ok | the command succeeded |
| 1 | invalid | the flavor's grammar or semantics rejected the input (or `urn` named a flavor that emits no URN) |
| 2 | unknown_flavor | the named flavor is not ported, or the input is ambiguous across flavors; clap usage errors exit 2 too |
| 3 | artifact | a PARG envelope failed to load or verify |
| 4 | unmapped | `resolve` parsed the input but the resolver table carries no attested mapping |

The grammar artifacts are **bundled**: the binary embeds the same
checksummed envelopes the library and the wasm target load, verifies
each one's sha256 at first use, and consults no external artifact path
at runtime.

## The resolver

`pubid resolve` maps an identifier to its canonical publisher URL —
a data-driven, versioned table (`crates/pubid-core/data/resolver.json`,
embedded by `pubid::resolver`) plus the small render layer that
turns the canonical hash into the attested URLs (the `{slot}`
templates and the documented derived slots — the arXiv abs/DOI ids,
the EU ELI/CELEX pair, the IHO series pages, the UN symbol, the W3C
dated TR path, the JIS Webdesk id, the ETSI deliver path, the IALA
product key, the ITU code/revision chain, the NIST DOI id, the IEEE
legacy standard key, the ASTM store product key and the SAE DOI id).

The citation bar: **every entry cites its source** (the publisher's
own site or a documented deep-link scheme, with the probe receipt and
the date), and the suite re-parses each entry's example and re-asserts
the attested URL (`crates/pubid-core/tests/resolver.rs`) — an entry
whose pattern drifted from its citation fails the build. A URL
pattern that cannot be attested stays out of the table; those flavors
(`wmo`, `oasis`, `ogc`, `gb`, `gost`, `cen_cenelec`, `evs`, `ccsds`,
`plateau`, `ansi` and friends) resolve to `Unmapped` (exit 4) rather
than to an invented link. An entry may also carry `when`: hash slot
values the identifier must hold for the entry to match — the ETSI
kinds share one `_type`, so the kinds that have a deliver directory
are named there (the ETS kind stays `Unmapped`). `when_present` and
`when_absent` name the hash slots (dotted paths allowed) that must be
present or absent for the entry to match: an identifier shape with no
attested page (an ITU edition-word or qualifier face, an IEEE draft or
P-prefix designation, a NIST update or draft stage) stays `Unmapped`
instead of surfacing a render failure.

Attested today (52 URL entries over 21 flavors, table 1.2.0): `doi`
(doi.org), `ietf` (RFC Editor docs/info + the datatracker alternates;
the RFC/BCP/STD/FYI and Internet-Draft kinds), `w3c` (`/TR/{slug}/`
latest + the dated companion), `eu` (EUR-Lex ELI canonical + the
CELEX alternate), `arxiv` (abs pages), `xsf` (the XEP pages), `un`
(docs.un.org symbol resolution), `iana` (the assignments pages),
`ecma` (the standards landing pages, the technical-report pages and
the memento PDFs), `iho` (the iho.int series pages), `jis` (the JSA
Webdesk detail page), `etsi` (the deliver directories — the kinds with
a deliver tree: EN/TS/TR/EG/ES/ETR/I-ETS/GS/GR/GTS/SR/TBR/TCRTR/NET),
`iala` (the product pages — guideline/recommendation/standard/manual/
model-course/annex/publication), `isbn` (WorldCat's ISBN search),
`itu` (the `rec/T-REC-*`/`rec/R-REC-*` recommendation series pages,
the report publication pages, the Assembly resolutions + the dated
revision alternate, the handbooks, the radio regulations dated and
undated landings, and the operational-bulletin page), `nist` (the
`doi.org/10.6028/NIST.…` rows for the SP, FIPS, IR, TN, generic
identifier, GCR and NCSTAR series), `ieee` (the legacy
`standards.ieee.org/standard/{key}.html` published-standard deep
links), `astm` (the store.astm.org product keys for the standard,
manual, monograph, data-series, research-report, adjunct and technical
report kinds), `sae` (the `doi.org/10.4271/…` document DOIs), `oiml`
(the recommendation pages) and `omg` (the specification pages).
DOI mappings are attested for `ietf` (10.17487/RFCnnnn, cited on the
RFC Editor info pages), `arxiv` (10.48550/arXiv.…, printed on every
abs page), `nist` (10.6028/NIST.…, NIST's own DOI prefix) and `sae`
(10.4271/…, SAE's own DOI prefix); the ISO/IEC DOI patterns wait for
an attested publisher-side scheme.

## Layout

```
crates/pubid-core/    the published `pubid` crate
  src/           lib, one module per flavor, conformance checker, resolver, errors
  src/bin/       the `pubid` CLI and the `pubid-mcp` server (feature-gated)
  artifacts/     vendored PARG artifact(s)   (+ VENDORED_FROM.md)
  fixtures/      vendored testsuite slice(s) (+ VENDORED_FROM.md)
  data/          resolver.json — the versioned publisher-URL table
crates/conformance/  the `conformance` runner binary
crates/pubid-wasm/   the wasm target (built pkg/ is gitignored)
crates/worker-resolver/  the HTTP resolution service (the Workers deployment)
pins.yaml            pinned testsuite + grammar refs (single source)
.github/workflows/   CI
```

## The wasm target (crates/pubid-wasm)

`pubid-wasm` compiles the `pubid` crate + the grammar-artifact runtime to
wasm-bindgen/wasm-pack for the site playground — a thin JS-facing shim
over the same checksum-verified artifacts, no grammar logic of its
own. The JS surface mirrors the Rust API:

| export | the Rust mirror |
| ------ | --------------- |
| `pubid_version()` | the crate version |
| `pubid_flavors()` | `implemented_flavors()` |
| `pubid_parse(flavor, input)` | `FlavorImpl::parse` + the canonical forms (throws on rejection) |
| `pubid_try_parse(flavor, input)` | the same parse as a `{ ok, result?, error?, code? }` verdict (never throws) |
| `pubid_detect(input)` | every ported flavor that accepts the input |
| `pubid_artifacts()` | the vendored-artifact receipts (checksum / semantics hash, by flavor) |
| `pubid_examples()` | the corpus-fed example rows (vendored slices, distilled) |

The parse report carries the typed tree (the canonical `_type`-tagged
attribute hash), the canonical human, and the URN with its namespace
class (`urn` for the RFC 8141 forms, `mrn` for the
`urn:mrn:` guidance forms — IHO/IALA/WMO) — all three of the resolved
identity (parse → render → re-parse through the same flavor, the
corpus's own canonicalization rule, so an alias spelling reports the
canonical record, never its input-only facets). The verdict `code`
classes are `unknown_flavor`, `parse`, `invalid`, `artifact`.

The grammar artifacts are **bundled**, not fetched: the ported
flavors' envelopes total a few hundred kilobytes of JSON, so the
playground stays a fully client-side, zero-round-trip parse; the
envelopes are the vendored checksummed ones from the `pubid` crate
(`/pins.yaml`), and the 11 MB corpus fixtures stay out of the bundle
(the linker GCs the unreferenced slice data; only the distilled
`examples.json` rides along). Release bundle at `wasm-opt -O3`: ~2.6 MB
raw, ~850 KB gzipped. CI uploads the built pkg as the
`pubid-wasm-web-<sha>` workflow artifact the site pins.

Build and test:

```
wasm-pack build crates/pubid-wasm --target web --release
wasm-pack test --node crates/pubid-wasm
```

The target is `web`: the glue fetches the `.wasm` through its own
`init()` with no bundler assumptions, so the built pkg serves as a
plain static asset and the playground loads it with a dynamic import.

The `pubid_examples` gate test re-parses every example row through its
flavor, so a slice refresh that moves a row fails the suite.

## The MCP server (crates/pubid-core, feature `mcp`, the `pubid-mcp` binary)

pubid as [Model Context Protocol](https://modelcontextprotocol.io)
tools (pubid-rs#32): every AI agent can parse, validate, detect,
resolve and render standards identifiers through the official Rust MCP
SDK (`rmcp`), stdio transport first. The crate publishes as
`pubid-mcp`; the binary installs with `cargo install pubid --features mcp`,
and an MCP client config serves it as a local tool server:

```json
{ "mcpServers": { "pubid": { "command": "pubid-mcp" } } }
```

Six read-only tools; every one returns the same JSON shapes as the
the `pubid` CLI `--json` output (one contract, three surfaces:
CLI/MCP/wasm), carried as the result's `structuredContent` and as a
text block:

| tool | returns |
| ---- | ------- |
| `pubid_parse(input, flavor?)` | the `parse --json` shape: `{input, flavor, type, hash, human, urn, urn_scheme}` |
| `pubid_urn(input, flavor?, scheme?)` | the `urn --json` shape: `{input, flavor, type, urn, urn_scheme}`; `scheme` (`urn`\|`mrn`) demands the namespace class |
| `pubid_detect(input)` | the `detect --json` shape: the accepting flavor names as an array (empty: none — not a failure) |
| `pubid_resolve(input, flavor?)` | the `resolve --json` shape: `{input, flavor, type, url, alternates, doi, doi_url, source}` |
| `pubid_flavors()` | the flavor inventory: the ported flavor names as an array |
| `pubid_validate(input, flavor?)` | the `parse_ok` verdict: `{input, parse_ok: true, flavor}` or the failure `{input, parse_ok: false, error_class, error, position}` |

A rejected input is a **tool-level** error result (`is_error: true`)
whose JSON payload carries a stable `error_class` — `parse`, `invalid`,
`unknown_flavor`, `ambiguous`, `artifact`, `unmapped`, `not_urn`,
`scheme_mismatch` — and, when the grammar names one, the `position`
mirror of the engine's deepest failure: `{offset, line, column}` as
Integers plus the `expected` labels at that position (the gem #804
retention contract: errors carry Integer positions). `pubid_validate`
without a flavor surfaces the closest attempt: the grammar that got
furthest into the string wins, first in canonical flavor order on
ties.

The grammar artifacts and the resolver table load exactly as they do
for the CLI and the wasm target: the `pubid` crate's embedded,
checksum-verified envelopes and `data/resolver.json` — no external
artifact path at runtime, no grammar logic in this crate. The Workers
HTTP transport of the same contract is the resolution service below;
the site's AI-integrations doc page ships with the site PR.

## The resolution service (crates/worker-resolver, the Workers deployment)

The same contract over HTTP (pubid-rs#31): identifier → typed parse +
canonical publisher URL, deployed to Cloudflare Workers — the
relaton-api-js pattern, self-deployable by any org. The endpoint
shapes are the MCP tool payloads verbatim (**one contract, four
surfaces: CLI / MCP / wasm / HTTP**):

| endpoint | returns |
| -------- | ------- |
| `GET /{identifier}` | the full document: parse + URN/MRN + `parse_ok` + the resolver mapping |
| `GET /parse/{identifier}` | the `parse --json` shape |
| `GET /urn/{identifier}` | the `urn --json` shape (`?scheme=urn\|mrn` demands the class) |
| `GET /detect/{identifier}` | the accepting flavors (empty is an answer) |
| `GET /validate/{identifier}` | the `parse_ok` verdict (always 200) |
| `GET /resolve/{identifier}` | the `resolve --json` shape |
| `GET /flavors`, `/openapi.json`, `/health` | the inventory, the OpenAPI 3.1 doc, the metadata |
| `GET /chain/{identifier}` | the v2 contract (the live-edition chain over the document graph, pubid#806: `relations` + attested recall + `current`) |

Unparseable identifiers are structured 400s with the Integer
`position` (the #804 contract) and never a 500; unattested mappings
are structured 404s (`unmapped`), never invented links. Every
grammar-level rejection emits a `pubid-grammar-miss/v1` telemetry
event through `console.log` — Workers Logpush captures the JSONL and
pubid-grammar's intake pipeline triages it into the grammar-round
loop, the consumer side of the loop live.

Deploy from `crates/worker-resolver` (`rustup target add
wasm32-unknown-unknown`, `cargo install worker-build@0.9`, `npx
wrangler deploy`); `npx wrangler dev` serves it locally. The crate
README carries the full contract, the status-code table and the
local receipt round.

## Conformance status (measured)

Fifty-nine flavors are ported: `doi` (bootstrap), the
wave-2 render-layer flavors `isbn`, `iana`, `oasis`, `xsf`, `un`,
`ogc`, `ietf`, `w3c`, the wave-3 mid-fleet flavors `api`, `amca`,
`nesc`, `ire`, `ansi`, `ecma`, `gb`, `gost`, the wave-3 tier
`plateau`, `evs`, `ccsds`, `cen_cenelec`, `jis`, `etsi` (the
big-corpus flavors — `etsi` alone is 24,718 rows), the new-flavor
round `eu`, `arxiv` (pubid#752/#753, the EU legal acts and the arXiv
e-prints), the S-158 round `iho` (pubid#774/#775), the `wmo` widening
(pubid#763), the `iala` S-100 family (pubid#772/#777), the IEC
rounds (`iec` — the scoped port, no corpus gate: its module tests
carry the gate), `nema`, and the flavor-parity port `iso` (pubid#50:
the 19-class ISO surface — the document types, the typed-stage draft
ladder, the supplement chains, the directives and their supplies, the
bundled `+` face), the flavor-parity port `ieee` (pubid#50: the
23-class IEEE surface — the standards, the project drafts, the
typed-stage ladder, the supplement chains, the multi-designation
wrappers, the joint developments and the AIEE/IRE/NESC series), and
the flavor-parity port `itu` (pubid#50: the 17-class ITU surface — the
Recommendations, the independently numbered Reports and Resolutions,
the Handbooks, the Operational Bulletin, the Radio Regulations, the
study-group Questions, the contributions, the combined designations,
the five supplement types, the annex/appendix wrappers and the
common-text twin), the flavor-parity port `nist` (pubid#50: the
21-class NIST surface — the series classes (SP, FIPS, IR, HB, TN,
CIRC, CRPL, RPT, MONO, MP, GCR, NCSTAR, OWMWP, NSRDS, LCIRC, CS, CS-E,
CSM), the supplement wrapper, the untyped base and the dated document,
the NBS-era historical series, the `FIPS PUB` face, the `/Upd` update
components, the MR form and the `sup` supplement markers), and the
flavor-parity port `bsi` (pubid#50: the 30-class BSI catalogue
surface — the British Standard series with the slash supplement
codes, the bracketed iterations and the print/revision codes, the
aerospace prefixes, the `DD`/`PD`/`PAS`/`TS` typed-stage heads, the
`BSI Flex` version/month forms, the addendum and word-supplement
documents, the bundles and sets, the consolidated editions, the
adopted European norms and international standards and the national
annex, with the Ruby-side `preparse` folds mirrored), and the
flavor-parity port `asme` (pubid#50: the single `pubid:asme:standard`
leaf — the standards, the multi-char designators (`BTH-1`, `PASE`,
`V&V`), the Boiler and Pressure Vessel Code family (`BPVC COMPLETE CODE
BIND`, the dotted `BPVC.CC.BPV` / `BPVC.SSC.XI.II.V.IX` / `BPVC.II.D.C`
/ `BPVC.VIII.1_ES` forms and the dashed `BPVC-CC-BPV` code-case
supplements, which the catalogue lists as separate documents), the PTC/TR
space-separated numbers, the `(Rnn)` reaffirmations, the draft years
(`20XX`/`202X`) with their parenthetical revisions and bracketed notes,
the `Handbook` flag, the CSA dual-publication numbers and the
`CSA …/ASME …`, `API …/ASME …`, `ISO/ASME` and `ASME/ANS` joint
publications), the flavor-parity port `jcgm` (pubid#50: the
five-class JCGM surface — the numbered and named guides (`JCGM 100:2008`,
`JCGM VIM-3`), the GUM series (`JCGM GUM-6:2020`, the `gum.N` URN
number form), the numbered committee meetings with their naive ordinals
(`JCGM 11st Meeting (2006)`, the date optional), and the amendments and
corrigenda as supplement chains over their guide (`JCGM 100:2008/Amd 1:2026`
with its dotted input-only spelling, `JCGM 101:2008/Cor 1:2009` and the
word-form `JCGM 200:2008 Corrigendum`), with the base rebuilt from the
artifact's flat `supp_*` captures, the date serialized flat as
`year`/`month`/`day`, and the single-letter language faces `(E/F)`), and
the flavor-parity port `omg` (pubid#50: the single
`pubid:omg:specification` leaf — the spec-family acronym as the URL
segment (`UML`, `DDS-XTypes`, `EDMC-FIBO/BE`, `VSIPL++`, `smartant`), the
loose versions (`1.0`, `2.5.1`, `5 beta 3`, `2.5 beta`), and the document part (`Superstructure`, `PDF`) that prints
behind a space and makes the slash spelling a normalizing parse), and the
flavor-parity port `sae` (pubid#50: the single `pubid:sae:identifier`
class that IS the document type — the family table (`AMS`, `AS`, `J`,
`ARP`, the transferred military/industry series that keep their hyphen:
`AMS-QQ-A-250`, `GEIA-STD-0001`, `EIA-649`, and the wave-4 joint
families), the hyphen-free Crossref DOI spellings folded onto the printed
form, the revision letters against the metric `M` of a J / JA report, the
USCAR dash revisions, the slash parts with their own revisions, the `_A1`
amendment tail, the `_YYYYMM` / `:YYYY` edition dates, the supplemental
designations folded into the designation (`SUP1` supplements,
`-APPNDX1` appendices, the AMS material parts, the sections, the
certified-power programme codes, the underscore marks and the lettered
legacy families)), and the flavor-parity port `astm` (pubid#50: the
9-class `pubid:astm:` surface — the lettered `A`–`G` standards with the
`A240/A240M` dual-unit face and the 2-or-more-digit year read through the
reference's `<= 24` pivot, the digit-only `5xxxx` ISO/ASTM dual-published
series, the research reports whose numbers restart per committee, the
manuals with the `TP` designation and the `-SUP-` supplement, the
monographs, the data series with their letter suffix / `S` subseries /
`HOL` marker, the technical reports with the no-separator `ISO/ASTMTR…`
face, the adjuncts whose designation IS the index number, and the work
items in progress; identity is kept in the flat code columns the gem's
`Identifiers::CodeNumber` installs, so the composed `code` component is
re-derived and never serialized), and the flavor-parity port `tgpp`
(pubid#50: the 3GPP two-class surface — the Technical Specifications and
the Technical Reports with their letter suffixes (`U`, `dcs`, `ext`),
the hyphen parts (`29.198-04-1`), the verbatim release tokens (`REL-4`,
`Ph2`, `UMTS`, `Release 2000`) and the versions, both trailing qualifiers
optional (the bare `3GPP TS 23.207` partial reference); the canonical
render omits the `3GPP ` token, the URN drops only its trailing empty
segments; the `_type` / URN namespaces spell `3gpp` while the module and
the testsuite directory spell `tgpp`), and the flavor-parity port `idf` (pubid#50: the
five-class IDF surface — the International Standards and the Reviewed
Methods on the 25-row typed-stage registry (the `PWI` … `FDIS` and
`PWI RM` … `PRF RM` ladders, the withdrawal stages, `NWIP` / `FPD` /
`Fpr` as aliases), the stage iterations (`IDF/CD 123.2:2010`), the
dash parts and subparts, the amendments / corrigenda as supplements over
their base (rebuilt from the artifact's flat `base_*` captures), the
`(E/F)` language tail and the `(all parts)` wrapper; the `type` / `stage`
/ `typed_stage` components serialize with every nil or EMPTY field
dropped, which is why the published International Standard's empty type
segment stays in the URN — `urn:idf:117:2016:`), and the PFS-compiled
twin `doi_pfs` (pubid#50: the compiled alias of the `doi` scheme — its
grammar is pubid-grammar's `definitions/doi.pfs` compiled into the
vendored envelope, and the definition declares the scheme-canonical wire
tag and URN namespace, so the twin parses through its own envelope and
returns the coded `doi` identity; the compiled pattern captures the whole
`10.` registrar face where the coded grammar captures the digits behind
its literal, which is the only difference between them), and the
PFS-compiled twin `cen_pfs` (pubid#50: the compiled alias of the
`cen_cenelec` scheme — the definition declares the `pubid:cencenelec:`
wire tags and the `cen` URN namespace, so the twin builds the coded
`cen_cenelec` identity over its own flat bound map: the declared
type-position and publisher-position tokens select the class, the
`prEN`/`FprEN` draft stages serialize as their typed-stage codes, the
`part` / `part_separator` columns bind flat, the `supplement_kind` run
folds into the
amendment/corrigendum wrapper or the consolidated edition, and the
adopted-base dispatch carries the ENV switch, the glued edition face and
the implicit IEC adoption)), and the PFS-compiled twin `calconnect_pfs`
(pubid#50: the compiled CalConnect scheme — the crate carries no coded
`calconnect`, so the twin is the scheme's identity; `CC 11001:2024`, the
`CC/DIR` series faces, `CC/WD 51017:2024-07-23`, the flat
`year`/`month`/`day` date columns, the human's month+day-conditional
calendar tail and the `urn:calconnect:` URN), and the PFS-compiled twin
`bsi_pfs` (pubid#50: the compiled BSI catalogue alias — the designation
tokens `PAS` / `PD` / `DD` / `TS` carry the typed-stage trio and the
face-only `AMD` its class, the adopted-base dispatch parses the run with
the lead token's owning flavor (the `EN ISO …` / `EN IEC …` faces strip
`EN` and parse ISO / IEC directly, wrapped in the CEN adopted European
norm), the glued `ED` face lifts onto the wrapper, and the
`supplement_kind` run is the consolidated edition or the standalone
amendment), and the PFS-compiled twin `etsi_pfs` (pubid#50: the compiled
ETSI alias — the largest corpus a compiled flavor is bracketed against
(24,718 rows): the composed number face binds directly, the
`supplement_kind` run binds the bare face `A` / `C` and folds
last-wraps-first over the base standard, and the `ed.N` edition folds
onto `version` + `is_edition`),
and the flavor-parity
port `csa` (pubid#50: the eight-class CSA catalogue surface — the
standards, the SERIES designations, the Canadian Electrical Code
(`CSA C22.2 NO. 286:23`), the `CAN/CSA-` and `CAN3-` national adoption
wrappers and the `CSA ISO/IEC …` international one (which hands the
wrapped document to the ISO / IEC flavor), the packages, the bundles
(`… + A1:15 + A2:21`) and the slash and comma combined designations;
the year carries a format cluster the `exclude` resets as a whole
(`year_format`, `year_prefix`, `original_year_4digit`, `french`), the
reaffirmation's printed width decides the space before `(R…)`, and
only the three single-document classes print a URN — the containers
and adoption wrappers render none, exactly as the reference's), and
the flavor-parity port `cie` (pubid#50: the ten-class CIE surface —
the standards (`CIE 015:2018`, the `S`-prefixed `CIE S 017/E:2011`, the
`D` series, the `DIS` draft stage), the joint publications, the dual
published standards, the identical-to-ISO documents, the conferences and
the proceedings papers, the tutorial bundles, the `-SPn` supplements, the
`/CorN` corrigenda (the numbered slash face and the consolidated
`CIE 249:2022-Cor1` dash face) and the comma-list bundles; `style` is the
sole separator and era field (`current`/`legacy`/`slash`), the
`language` component carries its four printed formats, and the builder
narrows one attribute hash per class), and the flavor-parity port
`bipm` (pubid#50: the six-family BIPM surface — the committee documents (`CCTF REC 2 (2012)`, the long English and
body-prefixed French faces, the number-less `CGPM DECL (1889)`, the bare
MRA form with its empty type segment), the meetings with their naive
ordinals (`CGPM 17th Meeting (1983)`, the French `10<sup>e</sup> réunion`),
the Metrologia journal, the SI Brochure (the `9e` editions, the versions,
the year ranges, the French `sur le SI` phrase and the derived products),
the mises en pratique and the Consultative-Committee guides; the `year` is
an integer, `form` defaults to `short` so the canonical hash drops it, and
the URNs are the guide-of-record's `v1` faces — the MEP and the guide
carry none), and the flavor-parity port `easc` (pubid#50: the two
EASC interstate classes — the `ПМГ` rules and the `РМГ` recommendations, `<series>
[В ]<number>[-<year>]`; both scripts parse (the Latin `PMG` / `RMG` / `V`
transliterations too) while the canonical render is always Cyrillic, the
`В` defense variant is stored as the Latin `V`, the two- or four-digit
year may sit behind an ASCII hyphen or a Russian typographic dash, and the
URN is `urn:easc:<series>[:<variant>]:<number>[:<year>]`).
and the coded port `calconnect` (pubid#50: the scheme whose compiled twin
`calconnect_pfs` landed first and carries its identity — the coded lane
parses `artifacts/calconnect.json` and returns that same
`pubid:calconnect:standard` identity, so every row's hash / human / URN is
byte-identical between the two lanes: `CC 11001:2024`, the `/series` faces
`CC/DIR 10006:2019` / `CC/A 0812-1:2008` / `CC/WD 51017:2024-07-23`, the
flat `year`/`month`/`day` date columns and the `urn:calconnect:` URNs; the
`CC` leading token stays with the twin, which claimed it first).
and the flavor-parity port `asd_stan` (pubid#50: the six ASD-STAN leaf
types over one flat attribute table — the European family (`ASD-STAN prEN
4650 P3`, `ASD-STAN EN 9100:2018`, `ASD-STAN TR 9255 P2`, the `P<n>`
provisional editions, the spaced and glued corrigendum spellings, and the
designator number keeping its dash part, so `ASD-STAN EN 9100-2018` is one
number with no year), the S-Series IPS specifications (`S1000D`,
`S1000D Issue 6.0`, `S2000M 3.1`, `SX000i`, the `ASD-STAN S 1000D`
prefixed spelling), the Simplified Technical English specification
(`ASD-STE100 Issue 8`, the glued `ASD-STE100-Issue 8`) and the SMS series
(`SM-0001 Issue C`, the dotted `SM-0001.01` supplement); the URN is
`urn:asd-stan:<pren|en|tr|ips|ste|sms>:<number>` plus the identity atoms in
order, and the printed separators / markers / prefixes are spelling facets
the canonical hash drops when they carry their default).
The `aia` port followed it (pubid#50: the four AIA leaf types — the
National Aerospace Standards program and the association's own
publications — over one flat attribute table, dispatched on the series
token alone: `MS` is a military standard, `AIA`/`SGC` a specification, a
report series letter a report, and every other series a part standard).
The part-standard faces are `NAS 1149`, `NAS488`, `NAS 1149 Rev 3`,
`NAS9300-003`, `NAS1121-NAS1128`, `NASM 24665`, `NASM21143/2`, `NAM 1113`
and `NA0132` / `NA 0132`; the military standards `MS 24665`,
`MS 24665RevA` and `MS 24665 Rev A`; the report `AIA R-017`; the
specifications `AIA-07500-001` and `SGC-1`; and the joint face
`AIA/NAS 979`, whose `AIA` token lands in `copublishers`. The URN is
`urn:aia:<part|ms|report|spec>:<number>` plus the identity atoms in
order (`urn:aia:part:1149:series.NAS:rev.3`,
`urn:aia:ms:24665:series.MS:rev.A`, `urn:aia:report:017:rseries.R`), and
the series separator / revision marker are spelling facets the canonical
hash drops at their default. The S-Series IPS codes the AIA site also
lists stay on `asd_stan` — one designation, one flavor).
The `adobe` port (the benchmark-parity round) is the two Adobe leaf
types: the numbered technical notes (`Adobe TN 5014`, the legacy
`Adobe Technical Note #5014`, the `ATN5014` alias, the bare number and
the filename slug) and the slug-keyed named publications with their
dotted version split (`adobe-japan1-7`, `pdf-reference-1.7`); the URNs
are `urn:adobe:tech-note:<number>` and
`urn:adobe:publication:<slug>[:v<version>]`. The same round grew the
`iec` port: the working-document class (the TC-scoped ballot documents
`1/2457/FDIS`, `100/3601(F)/FDIS`, `CIS/A/1358/INF` and the
work-programme registrations `PNW 1-1597 ED1`, `PWI TR 100-36 ED1`) and
the IECEE / IECEx test report forms (`IECEE TRF 10079-1A:2020`, the
embedded CISPR form `IECEE TRF CISPR 11A:2008`) joined the
consolidated-chain surface.
The same round closed the iec residual: the draft-stage supplement
faces (`IEC 60038-1/DAM 1`, `…/FDAM 1`, `…/FPDAM 1`, `…/PDAM 2`,
`…/DCOR 1.3`, `…/CDCOR 1`, `…/FDCOR 1`, `…/DISH 1`, `…/CDISH 1`, the
legacy prefix ballot spelling `IEC/FDAM 60038-1` and the standalone
`IEC/DCOR 60038-1`), the `+A1` consolidated shorthand, the FRAGC
corrigendum fragment, the `languages` / `stage_iteration` / `undated`
document facets, the `OperationalDocument` head (`IECEE OD 2010`) and
the `Parser.normalize_input` tab / `, Ed.` / IEV normalizations.
The `ashrae` port (the benchmark-parity round, pubid#50) is the two
single-document leaves — `Standard` and `Guideline`, whose `number` is
the relaton index key (`90.1`, `90A,B,C`, `0.3P`) — and the five
supplement leaves: `Addendum` (`ASHRAE Addendum a to Standard 15-2001`,
the `ANSI/ASHRAE Addendum a to ANSI/ASHRAE Standard 15-2019` joint face),
`CombinedAddenda` (`ASHRAE Addenda c and d to Standard 15-1994`),
`Errata` (`ASHRAE Guideline 0-2005 Errata (September 28, 2011)` — the
date, padded to two digits, is the erratum's identity),
`Interpretation` (`Interpretations for Standard 15.2-2022`) and
`AddendaPackage` (`ASHRAE Standard 52.2-1999: Addenda Supplement
Package`). The builder mirrors the reference's wrapper-key dispatch, and
the flavor carries the gem's pre-parse ingestion normalization
(`Parser.normalize_input`). The URN of a document is
`urn:ashrae:<number>[:<year>]:<type>` plus `[:<suffix>]
[:reaff.<year>][:copub.<copublisher>]`; a supplement's is its base's URN
plus one marker segment (`add.a`, `adds.a-b`, `errata.2008-10-10`,
`interp`, `pkg.supplement-package`).
The `oiml` port followed (pubid#50): the seven code-column leaves
(`OIML R 111:2004`, `OIML B 18:2018`, `OIML D 11`, `OIML V 2:2012`,
`OIML G 1-100:2008`, `OIML E 5 6th Edition 2015 (E)`, `OIML S 6:2011`),
the `OIML-CS` certification-system family (`OIML-CS PD-05 Edition 6
(Amendment 1)`), the `A|B` dual-published wrapper (`ISO 4064-1:2024|OIML
R 49-1:2024`), the draft (`OIML D 31 1CD`), the amendment / errata /
annex supplements (`Amendment (2004) to OIML D 2 (E)`, `OIML R 138:2009
Amendment 1`, `OIML R 60 Annex A Edition 2013 (E)`) and the Bulletin
article locator. The URN is `urn:oiml:<type>:<code>[:<year>][:<stage>]
[:<iteration>][:<language>]` (`urn:oiml:r:134-2:2004:e`), with the
`OIML-CS` and Bulletin faces on their own locators.
Measured against the testsuite at the pinned ref — every gated case
passes, nothing hidden:

| flavor         | gated cases |  parsed | rejected (negatives) | rendered |  hashes |    urns | deserializes |
| -------------- | ----------: | ------: | -------------------: | -------: | ------: | ------: | -----------: |
| doi            |           3 |       6 |                    4 |        6 |       3 |       3 |            3 |
| doi_pfs        |           3 |       6 |                    4 |        6 |       3 |       3 |            3 |
| cen_pfs        |         201 |     201 |                    9 |      201 |     201 |     201 |          201 |
| calconnect_pfs |         189 |     189 |                    8 |      189 |     189 |     189 |          189 |
| bsi_pfs        |       1,041 |   1,071 |                   57 |    1,071 |   1,041 |   1,041 |        1,041 |
| etsi_pfs       |      24,718 |  24,718 |                    0 |   24,718 |  24,718 |  24,718 |       24,718 |
| isbn           |           3 |       5 |                    4 |        5 |       3 |       3 |            3 |
| iana           |          30 |      30 |                    5 |       30 |      30 |      30 |           30 |
| oasis          |          45 |      45 |                    0 |       45 |      45 |      45 |           45 |
| xsf            |          51 |      51 |                    0 |       51 |      51 |      51 |           51 |
| un             |           4 |       5 |                    5 |        5 |       4 |       4 |            4 |
| ogc            |          88 |      88 |                    6 |       88 |      88 |      88 |           88 |
| ietf           |       2,526 |   2,526 |                    0 |    2,526 |   2,526 |   2,526 |        2,526 |
| w3c            |          29 |      29 |                    0 |       29 |      29 |      29 |           29 |
| api            |         252 |     318 |                    0 |      318 |     252 |     252 |          252 |
| amca           |          42 |      55 |                    5 |       55 |      42 |      42 |           42 |
| nesc           |          11 |      19 |                    0 |       19 |      11 |      11 |           11 |
| ire            |           1 |       1 |                    0 |        1 |       1 |       1 |            1 |
| ansi           |         208 |     208 |                    0 |      208 |     208 |     208 |          208 |
| ecma           |         833 |     839 |                    0 |      839 |     833 |     833 |          833 |
| gb             |          10 |      10 |                    5 |       10 |      10 |      10 |           10 |
| gost           |         199 |     399 |                    0 |      399 |     199 |     199 |          199 |
| plateau        |         118 |     119 |                    0 |      119 |     118 |     118 |          118 |
| evs            |          53 |      53 |                    0 |       53 |      53 |      53 |           53 |
| ccsds          |         491 |     492 |                    0 |      492 |     491 |     488 |          491 |
| cen_cenelec    |         201 |     211 |                    9 |      211 |     201 |     201 |          201 |
| jis            |      10,575 |  10,576 |                    0 |   10,576 |  10,575 |  10,575 |       10,575 |
| etsi           |      24,718 |  24,718 |                    0 |   24,718 |  24,718 |  24,718 |       24,718 |
| eu             |          15 |      35 |                    7 |       35 |      15 |      15 |           15 |
| arxiv          |          14 |      21 |                   15 |       21 |      14 |      14 |           14 |
| wmo            |         540 |     558 |                   12 |      558 |     540 |     540 |          540 |
| iho            |         184 |     214 |                    4 |      214 |     184 |     184 |          184 |
| iala           |         880 |     900 |                    6 |      900 |     880 |     718 |          880 |
| nema           |           7 |       8 |                    0 |        8 |       7 |       7 |            7 |
| iso            |       8,169 |   8,386 |                    3 |    8,386 |   8,169 |   8,169 |        8,169 |
| ieee           |       9,720 |  16,861 |                   59 |   16,861 |   9,720 |   9,720 |        9,720 |
| itu            |       3,256 |   3,256 |                    0 |    3,256 |   3,256 |   3,256 |        3,256 |
| nist           |      19,834 |  22,260 |                    0 |   22,260 |  19,834 |  19,834 |       19,834 |
| bsi            |       1,644 |   1,746 |                   57 |    1,746 |   1,644 |   1,644 |        1,644 |
| asme           |         958 |   1,192 |                    0 |    1,192 |     958 |     958 |          958 |
| jcgm           |          31 |      33 |                    0 |       33 |      31 |      31 |           31 |
| omg            |          21 |      21 |                    5 |       21 |      21 |      21 |           21 |
| sae            |          53 |      53 |                    3 |       53 |      53 |      53 |           53 |
| astm           |         320 |     398 |                    0 |      398 |     320 |     320 |          320 |
| tgpp           |          32 |      32 |                    0 |       32 |      32 |      32 |           32 |
| idf            |          77 |     127 |                    9 |      127 |      77 |      77 |           77 |
| csa            |         832 |     902 |                   80 |      902 |     832 |     231 |          832 |
| cie            |         366 |     366 |                    0 |      366 |     366 |     366 |          366 |
| bipm           |         107 |     112 |                    5 |      112 |     107 |      71 |          107 |
| easc           |         167 |     167 |                    0 |      167 |     167 |     167 |          167 |
| calconnect     |         189 |     189 |                    8 |      189 |     189 |     189 |          189 |
| asd_stan       |         142 |     142 |                    0 |      142 |     142 |     142 |          142 |
| aia            |         274 |     274 |                    0 |      274 |     274 |     274 |          274 |
| aami           |          69 |      96 |                   10 |       96 |      69 |      69 |           69 |
| ul             |          12 |      14 |                    4 |       14 |      12 |      12 |           12 |
| adobe          |           3 |       5 |                    0 |        5 |       3 |       3 |            3 |
| ashrae         |       2,178 |   3,657 |                    0 |    3,657 |   2,178 |   2,178 |        2,178 |
| oiml           |          90 |      94 |                    5 |       94 |      90 |      90 |           90 |
| **all**        | **116,827** | **129,107** |              **413** | **129,107** | **116,827** | **116,025** |  **116,827** |

Counts: `parsed` covers the canonical humans plus every non-normalized
alias spelling; `rejected` covers the `_negative.yaml` rows (plus the
doi/isbn builder-layer rejections the flavors enforce); `rendered`
covers every human compared byte-for-byte; `hashes`/`urns` the deep
comparisons against the corpus (a flavor emits no URN where the
reference emits none — the ccsds language rows the reference's own
`to_urn` raises on, and the iala slug publications with `to_urn = nil`);
`deserializes` the `from_hash(to_hash())` round-trips. All ledgers
except `api` and `ieee` are `clean: true`, so every flavor gates; the
api ledger is `clean: false` with a documented ceiling of 162 known
mismatches (`tests/api/_status.yaml`), and the port measures zero at the
pinned ref, so the run exits green. The `ieee` ledger is dirty at the pinned testsuite ref
(`clean: false`, 6 documented known mismatches); the port measures
zero mismatches against the pinned slice (the testsuite's own
`_status.yaml` documents residual reference divergences the frozen
corpus no longer shares), under its ceiling, so the run exits green.
The `itu` slice carries no `_negative.yaml` and a clean ledger, so all
3,256 of its rows gate. The `nist` slice is clean too (19,834 gated
cases, no `_negative.yaml`) so every one of its rows gates. The `bsi`
slice is clean too — 1,644 gated cases plus 57 `_negative.yaml` rows
rejected — so every one of its rows gates. The `asme`, `jcgm` and
`astm` slices are clean and carry no `_negative.yaml` (958, 31 and 320
gated cases), so all of their rows gate; the `omg` slice is clean with 21
gated cases plus 5 `_negative.yaml` rows; the `sae` slice is clean with 53
gated cases plus 3 negatives; the `tgpp` slice is clean with 32 gated
cases and no negatives; the `idf` slice is clean with 77 gated cases (127
parses incl. its 50 aliases) plus 9 `_negative.yaml` rows; the `csa`
slice is clean with 832 gated cases (902 parses incl. its aliases) plus
80 `_negative.yaml` rows.
The `cie` slice is clean with 366 gated cases (no `_negative.yaml`).
The `bipm` slice is clean with 107 gated cases plus 5 `_negative.yaml` rows.
The `easc` slice is clean with 167 gated cases (no `_negative.yaml`).
The `calconnect` slice is clean with 189 gated cases plus 8 `_negative.yaml` rows.
The `asd_stan` slice is clean with 142 gated cases (no
`_negative.yaml`). It was the first slice vendored at its own flavor-only
pin, the shape the `wmo`, `iho` and `iala` slices had before their bytes
collapsed into `testsuite_ref`; the pin collapsed the same way at the
v2.0.102 corpus freeze — the slice is byte-identical there, so the
generic gate reads it at `testsuite_ref` again.
The `aia` slice is clean with 274 gated cases (no `_negative.yaml`); its
flavor-only pin collapsed with the asd_stan one, for the same reason.
The `ashrae` slice is clean with 2,178 gated cases (3,657 parses incl.
its aliases) and no `_negative.yaml`, so every row gates.
The `oiml` slice is clean with 90 gated cases (94 parses incl. its
aliases) plus 5 `_negative.yaml` rows.
The `aami` slice is clean with 69 gated cases (96 parses incl. its 27
aliases) plus 10 `_negative.yaml` rows; the corpus landed with the
v2.0.102 freeze (pubid#921/#946), after the port did.
The `ul` slice is clean with 12 gated cases plus 4 `_negative.yaml` rows;
its corpus landed in the same round (pubid#930).
The `doi_pfs` slice is the first PFS-compiled twin (pubid#50): clean (0
known mismatches), 3 gated cases plus 4 `_negative.yaml` rows, and every
row's hash / human / URN byte-identical with the coded `doi` slice's — the
twin is the compiled alias of the same scheme, so it parses through its
own envelope and returns the coded `doi` identity.
The `cen_pfs` slice is the second PFS-compiled twin (pubid#50): clean (0
known mismatches), the 14 class fixtures (201 gated cases) plus 9
`_negative.yaml` rows; every row's hash / human / URN is byte-identical
with a coded `cen_cenelec` row, so the twin builds the coded `cen_cenelec`
identity (the flat `part`/`part_separator` bound map, the declared
type/stage tokens, the `supplement_kind` run, the adopted-base dispatch)
and reuses the coded renderers.
The `calconnect_pfs` slice is the third PFS-compiled twin (pubid#50): clean
(0 known mismatches), the single `standard.yaml` class fixture (189 gated
cases) plus 8 `_negative.yaml` rows. The crate carries no coded
`calconnect` flavor, so this twin IS the scheme's identity: the definition
declares `pubid:calconnect:standard` and the `calconnect` URN namespace,
and the model (the series, the number and the flat publication date — the
human prints the calendar tail only when both month and day are present,
the URN joins the date group with `-`) lives in
`crates/pubid-core/src/calconnect_pfs.rs`.
The `bsi_pfs` slice is the fourth PFS-compiled twin (pubid#50): clean (0
known mismatches); the 14 class fixtures (1,041 gated cases / 1,071
parses incl. its 30 aliases) plus 57 `_negative.yaml` rows. One row
keeps its pre-existing divergence: the standalone
`BS ISO 5593:1997/A1:2007` amendment (the coded flavor models that input
as a consolidated edition, the compiled twin as a bare amendment over
the adopted international standard). The twin builds the coded `bsi`
identity over its own flat bound map: the designation tokens
(`PAS` / `PD` / `DD` / `TS`, plus the face-only `AMD` and `Flex`) carry
the typed-stage trio, the `index_format` / `test_id` select leaves pick
the index and test-method classes (the `:` / ` ` format capture is
value-mapped to the stored `colon` / `space` column), the addendum
wrapper keeps its own `addendum_number` / `addendum_year` /
`addendum_type` / `separator` columns off the base leaf, the
adopted-base dispatch folds the spaced chain spellings (`ISO IEC` →
`ISO/IEC`, `ISO IEC IEEE` → `ISO/IEC/IEEE`, `EN IEC IEEE` →
`EN IEC/IEEE`) and parses the run with the lead token's owning flavor
(the `EN ISO …` / `EN IEC …` faces strip the `EN` token and parse ISO /
IEC directly, wrapped in the CEN adopted European norm; `IWA` routes to
ISO, `CISPR` to IEC), the glued edition face and the reaffirmation
marker lift onto the wrapper, the flat catalogue columns (edition,
padded month, supplement code, print code and separator, reaffirmation)
bind straight off the captures, and the `supplement_kind` run is the
consolidated edition (for a `+` run or a keyword-suffix `AMD1` /
`AMD AA` run, the member carrying `amd_suffix_form`) or the standalone
amendment (the coded renderer's standalone supplement prints behind its
slash and carries its `:amd:` / `:cor:` URN chain).
The `etsi_pfs` slice is the fifth and last PFS-compiled twin (pubid#50):
clean (0 known mismatches), the `etsi_standard.yaml` class fixture (24,550
rows), `amendment.yaml` (119) and `corrigendum.yaml` (49) — 24,718 gated
cases and no `_negative.yaml`. Every row's hash / human / URN is
byte-identical with a coded `etsi` row, so the twin builds the coded
`etsi` identity: the composed number face binds directly (no input-tail
re-read), the `supplement_kind` run binds the bare face `A` / `C` with
the ordinal per item and folds last-wraps-first over the base standard,
and the `ed.N` edition folds onto `version` + `is_edition`.
The embedded artifact suites (the envelopes' own accept/reject tests)
are green for every vendored envelope.

The 58 corpus slices measure the gated cases tabulated above; `iec` is
ported without a corpus slice (the scoped port — the full `tests/iec`
corpus exercises faces the port deliberately rejects, so its module
tests carry the gate).

CI additionally runs the conformance binary against a full clone of
pubid-testsuite at the pinned ref, not just the vendored slices.

## Pins

`pins.yaml` is the single source (same pattern as pubid-ts):

- `testsuite_ref` — pubid-testsuite commit the vendored fixture slices
  were byte-copied from (`crates/pubid-core/fixtures/testsuite/`,
  provenance + per-file sha256s in `VENDORED_FROM.md`).
- `grammar_ref` — pubid-grammar commit the vendored artifacts were
  byte-copied from (`crates/pubid-core/artifacts/`, provenance +
  per-file sha256s in its `VENDORED_FROM.md`).

CI checks out both refs and byte-compares (`cmp`) every vendored copy;
any drift fails the build. Refreshing means re-copying the files from
the new ref and updating `pins.yaml` + the `VENDORED_FROM.md` notes
together.

The pinned grammar ref is the parsanol 1.5.1.0 re-seal round (#129
stamp normalization): the envelopes are byte-identical grammars
modulo the producer stamp (`doi` carries the same `semantics_hash` as
the bootstrap artifact), and all nine load and self-test green under
the locked `parsanol = "0.20"` runtime.

## Track plan

1. **Done — bootstrap**: workspace, vendored-artifact loading, doi
   end to end (parse → hash → human → URN → aliases → deserialize),
   conformance runner, CI with drift gates.
2. **Done — wave 2, small render-layer flavors**: isbn, iana, oasis,
   xsf, un, ogc, ietf, w3c — per-flavor render functions over the
   bound hash, builder casts (isbn check digit, iana `registry` →
   `number`, oasis slug decomposition, ogc revision case, ietf pad
   strip + draft version split, w3c date split), URN templates,
   multi-type dispatch (ietf 5, w3c 11). 100% on every corpus.
3. **Wave 3 — the mid fleet**: etsi, gb, gost, ccsds, plateau, ecma,
   ansi, adobe, iala, ire, sae, api, amca, nesc, jcgm, idf,
   cen_cenelec, evs, jis (5–50 bindings), plus doi_pfs/calconnect_pfs.
4. **Wave 4 — the hard core** (largest artifacts, staged by binding
   count): astm, asme, bipm, oiml, csa, iho, itu, cie, iec, ashrae,
   bsi, nist, iso (the only artifact-level render spec in the fleet),
   ieee (122 bindings).

Flavor order follows the fleet's port-hard-first rule where practical;
small flavors ride the established pattern. A wave lands only when its
flavors pass their corpus conformance cleanly.

## Building

```
cargo build --all-targets
cargo test
cargo run -p conformance -- --all
cargo run -p conformance -- --flavor ietf --testsuite <checkout>/tests
cargo run -p pubid -- parse "W3C REC-html40-19980424"
cargo run -p pubid -- resolve "RFC 9110" --json
cargo run -p pubid -- smoke
```

Install the binary (it installs as `pubid`):

```
cargo install --path crates/pubid-core
# or, once the crate is on crates.io:
cargo install pubid
```

The Homebrew formula rides the fleet's tap once the crate publishes;
`cargo install` is the documented path today.

`cargo test` needs no network: the artifacts and corpus slices are
vendored. To run a flavor against a full pubid-testsuite checkout:

```
cargo run -p conformance -- --testsuite <checkout>/tests --all
```

## License

MIT — see [LICENSE](LICENSE).
