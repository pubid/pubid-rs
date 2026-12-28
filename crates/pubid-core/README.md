# pubid (Rust)

PubID parses, detects, resolves and renders **standards identifiers** —
ISO, IEC, IEEE, NIST, BSI, IETF, ITU, 3GPP, DOI, ISBN and more — over
the same checksummed PARG grammar artifacts every PubID engine uses, so
a printed designation becomes a typed identifier with a canonical human
form, a URN and a canonical hash.

This is the Rust engine of the [PubID](https://github.com/pubid) family
(the reference implementation is the `pubid` Ruby gem; `pubid-ts` is the
TypeScript engine). The grammars live in
[pubid/pubid-grammar](https://github.com/pubid/pubid-grammar).

## Install

```sh
cargo add pubid                    # the library
cargo install pubid                # the `pubid` command line
cargo install pubid --features mcp # also the `pubid-mcp` server
```

## Use

```rust
use pubid::conformance::Identifier;

// A ported flavor parses through its checksum-verified artifact.
let flavor = pubid::flavor_impl("ietf").expect("ported flavor");
let id: Identifier = flavor.parse("RFC 9110").expect("parses");
println!("{}", id.to_human()); // RFC 9110
println!("{}", id.to_urn().unwrap_or_default()); // the URN form
println!("{}", id.to_hash()); // the typed, canonicalized components

// Detection names the ported flavors that accept an input.
let flavors = pubid::accepting_flavors("RFC 9110");
// Resolution maps an identifier to its publisher URL through the
// attested resolver table; the chain walks the live-edition graph.
let resolved = pubid::resolve("RFC 9110", None).expect("attested");
let chain = pubid::graph::chain("IEC 60335-1:2001", None).expect("attested");
```

The ported flavors today (59; the parity gap is
[pubid/pubid-rs#50](https://github.com/pubid/pubid-rs/issues/50)): doi,
doi_pfs, cen_pfs, calconnect_pfs, bsi_pfs, etsi_pfs, isbn, iana, oasis,
xsf, un, ogc, ietf, w3c, api, amca, nesc, ire, ansi, ecma, gb, gost,
cen_cenelec, evs, ccsds, plateau, jis, etsi, eu, arxiv, wmo, iho, iala,
iec, iso, nema, aami, ul, ieee, itu, nist, bsi, asme, jcgm, omg, sae,
astm, tgpp, idf, csa, cie, bipm, easc, calconnect, asd_stan, aia, adobe,
ashrae, oiml.

`flavor.parse(input)` resolves the input to its canonical identity: the
typed hash and URN are those of the canonical render re-parsed through
the same flavor, so every spelling of one document yields one record.

## Command line

```sh
pubid parse "IEC 60335-1:2001" --flavor iec --json
pubid detect "RFC 9110" --json
pubid resolve "RFC 9110"
pubid chain "IEC 60335-1:2001"
pubid flavors
```

## Feature flags

| feature | default | adds |
|---|---|---|
| `cli` | yes | the `pubid` binary |
| `mcp` | no | the `pubid-mcp` Model Context Protocol server binary |
| `internal` | no | the repository's maintenance tools (never install) |

## Conformance

The repository's `conformance` crate replays the
[pubid-testsuite](https://github.com/pubid/pubid-testsuite) corpus over
every ported flavor in CI; the ported-flavor coverage is tracked in
[pubid/pubid-rs#50](https://github.com/pubid/pubid-rs/issues/50).

## License

MIT.
