# pubid-resolver — the pubid resolution service (Workers)

The HTTP surface of pubid: identifier → typed parse + canonical
publisher URL, deployable to **Cloudflare Workers** (the
[relaton-api-js] deployment pattern — self-deployable; any org can
run its own instance, there is no central service to depend on).
pubid-rs#31, the SOTA 2027 phase-2 program (umbrella pubid#809).

[relaton-api-js]: https://github.com/relaton/relaton-api-js

Every request runs through the same checksum-verified PARG artifacts
and the same flavor layer as the CLI, the MCP server, the wasm bundle
and the conformance runner — no grammar logic lives here, and the
JSON shapes are the pubid-cli `--json` output and the pubid MCP tool
payloads verbatim (**one contract, four surfaces: CLI / MCP / wasm /
HTTP**). The resolver mappings are `pubid`'s embedded
`data/resolver.json` table; a landing page that cannot be attested
never resolves to an invented link.

## The contract

`GET /{identifier}` returns the full resolution document — the typed
parse (`hash`, `human`), the URN/MRN forms, the `parse_ok` verdict
and the resolver mapping under `resolve` (canonical publisher URL,
alternates, attested DOI + `doi_url`, and the entry's citation):

```
GET /doi:10.1000/182
{
  "input": "doi:10.1000/182", "flavor": "doi",
  "type": "pubid:doi:resource",
  "hash": {"_type": "pubid:doi:resource", "prefix": "10.1000", "suffix": "182"},
  "human": "doi:10.1000/182", "urn": "urn:doi", "urn_scheme": "urn",
  "parse_ok": true,
  "resolve": {"url": "https://doi.org/10.1000/182", "alternates": ["https://dx.doi.org/10.1000/182"],
              "doi": null, "doi_url": null, "source": "..."},
  "resolve_error": null
}
```

The focused endpoints answer the CLI shapes alone:

| endpoint | returns |
| -------- | ------- |
| `GET /parse/{identifier}` | the `parse --json` shape (no resolver data) |
| `GET /urn/{identifier}` | the `urn --json` shape; `?scheme=urn\|mrn` demands the namespace class |
| `GET /detect/{identifier}` | every ported flavor that accepts the input (empty is an answer, not a failure) |
| `GET /validate/{identifier}` | the `parse_ok` verdict (always 200 — the verdict is the answer) |
| `GET /resolve/{identifier}` | the `resolve --json` shape |
| `GET /flavors` | the flavor inventory |
| `GET /openapi.json` | this service's OpenAPI 3.1 document |
| `GET /health` (`GET /`) | service metadata: versions, the commit it was built from, flavors, the vendored-artifact receipts (the corpus provenance) |
| `GET /chain/{identifier}` | the **v2 contract, live**: the live-edition chain over the document graph (pubid#806) — the edges the identifier states itself (`relations`), the attested edges the embedded dataset recalls (`incoming`), the ordered walk and the edition it names current; an edge-less input answers an empty chain |

Query parameter `?flavor=<name>` pins the flavor (skipping
detection); ambiguous inputs (the IHO/WMO shared S-numbers, say) are
a structured 400 naming the candidates. The identifier rides the
path — raw slashes included (`/doi:10.1000/182` ≡
`/doi:10.1000%2F182`), percent-encoded or not — and everything after
the first segment; the first segment is reserved when it names an
endpoint.

Status codes: **200** the endpoint answered; **400** the identifier
or the request cannot be served (unparseable with the stable
`error_class` and — when the grammar names one — the Integer
`position` `{offset, line, column}` per the #804 retention contract;
`unknown_flavor`; `ambiguous`; `scheme_mismatch`; malformed
percent-encoding); **404** the representation does not exist
(`unmapped` — parsed but the resolver table carries no attested
mapping; `not_urn`); **405** not GET/HEAD; every body is
`application/json`. Nothing ever 500s on a bad identifier.

## The telemetry (the grammar-miss consumer loop)

Every identifier-level rejection — a `parse_ok: false` verdict on
`/validate`, or a `parse`/`invalid` error class on the other
identifier endpoints — emits one `pubid-grammar-miss/v1` event (the
contract is pubid-grammar's [TELEMETRY-INTAKE.md]):

[TELEMETRY-INTAKE.md]: https://github.com/pubid/pubid-grammar/blob/main/docs/TELEMETRY-INTAKE.md

```json
{"input":"ISO/IEC 17025:2017/PAS 1","consumer":"pubid-resolver","context":"resolve","timestamp":"2026-11-30T06:33:18.536Z"}
```

The input travels **exactly as received** — whitespace and control
characters are often the finding. On Workers the glue logs each event
with `console.log`; Workers [Logpush] captures the JSONL lines (the
worker's `observability` flag is on in `wrangler.jsonc`), and the
intake pipeline triages them into the grammar-round loop:

[Logpush]: https://developers.cloudflare.com/logs/reference/logpush-configuration/workers/

```
rake telemetry:triage <misses.jsonl>   # in pubid-grammar
```

The emission is best-effort: a telemetry failure never affects the
response, and `/detect` emits no miss (an empty hit list is its
documented answer). Live receipt: under `wrangler dev` the miss lines
appear in the terminal log for each rejection.

## Deploy (self-deployable)

No Cloudflare credentials are needed to build; deploying is the
owner's action:

```
rustup target add wasm32-unknown-unknown   # the workerd artifact target
cargo install worker-build@0.9             # matches worker 0.9
npx wrangler login                         # once
npx wrangler deploy                        # from crates/worker-resolver
```

`wrangler.jsonc` runs `build.sh`, which stamps the worker with the
commit it is built from (`PUBID_BUILD_SHA`, a `-dirty` suffix for a
tree with uncommitted changes; `/health`'s `build_sha` reads it) and
runs `worker-build --release` (wasm32-unknown-unknown →
`build/index_bg.wasm` + the glue, `main` = `build/worker/shim.mjs`);
wrangler ships it to the workerd runtime. The
service name is `pubid-resolver`; rename it in `wrangler.jsonc` for a
private deployment. Local receipt (no account needed):

```
npx wrangler dev            # http://localhost:8787
curl -s localhost:8787/parse/RFC%209110
```

The full local receipt round (2026-11-30): `worker-build --release`
produced the 3.1 MB release bundle, `wrangler dev` booted workerd,
and every endpoint class answered live — `/health` (28 flavors, the
receipts), the bare document (`/doi:10.1000/182` with the resolver
mapping), the MRN emission (`/urn/IHO C-13 1.0.0`), the attested DOI
(`/resolve/RFC 9110` → `10.17487/RFC9110`), the Integer-position
400, the `parse_ok` verdict, the 501 seam, the 404 `unmapped`, the
405, `/openapi.json` (10 paths), and the miss JSONL lines in the
worker log.

## The architecture (why the core is worker-free)

The `worker` crate's `Request`/`Response` types are wasm-bindgen
backed and **panic when driven off wasm**, so the entire HTTP
contract lives in one pure function — `handle(method, path, query,
now) -> Reply` — that touches no runtime type, and the `#[event(fetch)]`
glue (`src/lib.rs`'s `worker_glue` module, ~30 lines) only converts
between the two worlds. The endpoint suite (`tests/http.rs`, 26
tests) runs natively under plain `cargo test`: every endpoint, the
error shapes, the telemetry events, the routing edges, and a sweep of
every vendored corpus slice (accept rows answer 200, reject rows
answer structured 400s, never a 500). The glue itself is covered by
the workerd receipt above; the wasm32 build is checked with
`cargo check --target wasm32-unknown-unknown`.

## Layout

```
src/lib.rs         the pure HTTP core (router, endpoints, error shaping, telemetry)
src/openapi.json   the served OpenAPI 3.1 document (the suite keeps it in lockstep)
src/worker_glue    the #[event(fetch)] wrapper (Request → handle → Response + console.log)
tests/http.rs      the endpoint suite (native, corpus-fed)
wrangler.jsonc     the deployment manifest (build.sh: the commit stamp + worker-build --release)
build.sh           the wrangler build command: stamps the commit, runs worker-build
```
