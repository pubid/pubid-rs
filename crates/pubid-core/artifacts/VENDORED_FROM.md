# Vendored artifact provenance

The `*.json` envelopes in this directory are byte-copied from
`pubid/pubid-grammar@dcd67cb97d6cdb512ed444584091e4786bb707a5`,
`artifacts/<flavor>.json` (see `/pins.yaml`, `grammar_ref`) — with two
flavor-only exceptions noted below (`ansi`, and the `eu` + `arxiv`
pair):

| flavor | sha256 (file) |
| ------ | ------------- |
| doi    | `448dba29b6222e87d41da3a06ae2cc23702822ff25a34dcece2b8215268efd6b` |
| iana   | `4eed6e4bc7585958653ac12df6395099a30126e259b54a1c70f88e1ca5f4aed0` |
| ietf   | `ed459ebebc336daf1af9e1b9ae0f27f19c873ad00fe994165f9920d7de957825` |
| isbn   | `689da0c5fef122b99f1b5d6c02339e46c9443590b9ec9b6ce81ff1b9300e73a0` |
| oasis  | `717fcfd6a61fc56c5f0dd33c181536e07e9bc16a511b415160af859bdea84cc5` |
| ogc    | `dc64972f391f51a537af35315c1954142e81c9b2810734745a92415576f3e3e9` |
| un     | `d201ee6387c0d45f84f18cb995a669d6d0f2d32a0b63f1627173623b0344c88a` |
| w3c    | `38fe8a4edcfa43b2f4d64f04187abaf40666439d7e1ad437ca3d1e3cdd8b6264` |
| xsf    | `b97d3fae6aebef1996c0e98c30d696ad7d6dabc5be9a8f6c9036bd8289e7aaf3` |
| api    | `870fb6cfd0d3b567dda4f453864cb57f5fb9ab4a8db85992e80c8ac2720a3acb` |
| amca   | `51ec2c39eae0e18e03bafbb4e34084053cfb64edab0a48fc959734b3e0200364` |
| nesc   | `a5e97216ce732f27ed44a60e2430a47316c53ebecbcd0ff52615d400819d433a` |
| ire    | `c5ce8862b73036a3bbee88c07dfbb7155e8e9a91e43a96907bd850456fa9f05f` |
| ansi   | `2f8eedf0a41668b59e68759a7d616160ed561e06a29eb0c570ec274f5d5e5148` |
| ecma   | `c00b04261a47f398fcd8596a1610587b39d57b00bc06b49e718e8131c75472ad` |
| gb     | `7724e6e1454eb7a680780e286a085049e85c1ef021ff5a35af16266c613d9b5f` |
| gost   | `830f339aa340cb2bf02687bc3d50a07a9f2946012f4f26aa7231080993b4ae50` |
| adobe  | `5ab76c704865b21e88abaadf90139a71c5a6c342e2532262a309c349f6dbd275` |
| eu     | `451aebe27c5f41859237adc45681cc98ab9e570cb63b989dadfb8053b7ec870d` |
| arxiv  | `4141a4489eff22ed82e64c46ab3d7b444fa694c75e53b622c6ee7b428ca20c31` |
| bsi_pfs    | `0cbe61d83f4be395794e63b69a9baedcac28820ea1aa95125e5d022b6fc913d7` |
| calconnect_pfs    | `87e7d595d07b8ad2e1e9cee0f7f896b9f6f26d3624d0cf86e72e5fb8887d1965` |
| ccsds    | `b378059148e23ec1404e7143245f2cc775b8c6e5173c02b5fa367596a039b55a` |
| cen_cenelec    | `a7c5ab96091d4b091a7981d0d2209c933a72aacdefb3b515ba9b7a2e5056ceb6` |
| cen_pfs    | `96af4e80467a0410479219f2b91bbfc941579aabdfb410e5a809c2b0e227b8d4` |
| doi_pfs    | `78d43db258fecf613fedc4694f41348a9044d36e0a986c046116bdbda3ee13b6` |
| etsi    | `b0b4d7409cfbfd2112504ddd694272627cb554b32341c5c3bbfa151485e6d8fe` |
| etsi_pfs    | `1c378f123a2078524a08acf001b3c6e80df5522993f1aa3e2ae2d542c2048d23` |
| evs    | `d3d278c9ec3ece8e864633a2fa39664ba270deea181c83e6a12deb47f79ae887` |
| jis    | `e06886e29d8b73b9492bc6d6146d8160485604568059c288c6fdfe9339c2a591` |
| plateau    | `9a98935831f11105e22a7d770b098b08c3d26b76f314452c6ca37d896cec93a7` |
| wmo    | `b8c08b293b8f33d68a044c1672c5930f7015d02e29f4b5b2a1d7148971b79f2c` |
| iho    | `9437df5a43953604c3157caadccb8dec71bbc01fe87347371ec20ac8c583ef78` |
| iala   | `6631e5e2e6cb9059c18778a1b8063e4b091591104e3f08e3daa602d8aadfe123` |
| iec    | `804de4747ddab8d1c9d506741509ac6fef3e70b5b4b9986dc1d431bc5d2951bd` |

Every envelope is artifact edition 2, shape `parsanol-tree/v2`, baked at
parsanol compiler 1.5.1.0 (the #129 re-seal round: the doi grammar is
byte-identical modulo the stamp — same `semantics_hash`, new
`compiler_version`/`checksum`/`validated` block). Each envelope
self-declares its canonical checksum, which parsanol verifies on load;
every envelope here loads and self-tests green under the locked
`parsanol = "0.20"` runtime.

The wave-3 round adds `ansi`, `ecma`, `gb`, `gost`, and `adobe` from
the same pinned ref. `adobe` is vendored without a ported flavor: the
flavor has no testsuite corpus (no `tests/adobe/` in the testsuite),
so the crate carries the envelope for the drift gate while the runner
reports it as vendored-not-ported — no ground truth, no invented
fixture.

The wave-3 tier adds `plateau`, `evs`, `ccsds`, `cen_cenelec`, `jis`,
and `etsi` (all ported with testsuite corpora), plus the five `_pfs`
envelopes `doi_pfs`, `calconnect_pfs`, `cen_pfs`, `etsi_pfs`,
`bsi_pfs` — vendored-only like `adobe`: the testsuite at the pinned
ref carries no `tests/<flavor>/` corpus for them (their composition
rounds live on open grammar/pubid PRs), so the crate carries the
envelopes for the drift gate with no ported flavor and no invented
ground truth. The `bsi_pfs` envelope is the pinned-ref byte content
(`0cbe61d8...`), not grammar main's newer rebake — the pinned refs in
`/pins.yaml` stay the single source for both sides.

The eu + arxiv envelopes come from a second, flavor-only grammar ref
(`a7e2363f29df`, the flavor commits themselves): the flavors postdate
the `grammar_ref` pin above, and the same commits carry the open
`bsi_pfs` rebake round (grammar #125), so the two flavors carry their
own pin (`grammar_ref_eu_arxiv` in `/pins.yaml`) and their own drift
gate. Every other artifact at that ref is byte-identical to the
`dcd67cb` pin, except `bsi_pfs`, which this repository deliberately
does not vendor yet.

CI fails the build when any file drifts from its pinned grammar ref.

The ansi envelope comes from a third, flavor-only grammar ref
(`a03d816b9241`, grammar #139, the open co-publisher list for the
gem's ANSI trailing-year round, pubid#760): the rebake postdates the
`grammar_ref` pin and rides with the itu flavor round (grammar
97c8f09, no itu flavor vendored here) and the open `bsi_pfs` rebake
(grammar #125), so it carries its own pin (`grammar_ref_ansi` in
`/pins.yaml`) and its own drift gate. Every other artifact that exists
at that ref is byte-identical to the `dcd67cb` pin above, except
`bsi_pfs`, which this repository deliberately does not vendor yet; the
`eu` + `arxiv` envelopes at that ref are byte-identical to the
`a7e2363` pin.

Refresh by re-copying the files from the new grammar ref and updating
the matching `grammar_ref*` entry in `/pins.yaml` together with this
note.

The wmo envelope comes from a fourth, flavor-only grammar ref. It
started at `26ecbaae7c4d` (the wmo flavor commit itself, grammar at
pubid#763 for the gem's WMO round) and now sits at `588687ec7de7`
(grammar #142, the widening: the volume faces, the compound editions
and the TD/JCOMM/GAW series, for the gem's widening round at pubid
7ac315d2 / 2.0.49): it postdates the earlier pins, so it carries its
own pin (`grammar_ref_wmo` in `/pins.yaml`) and its own drift gate.
Baked at parsanol 1.5.1.0, artifact edition 2; loads and self-tests
green (43/43) under the locked `parsanol = "0.20"` runtime.

The `iho` envelope comes from a flavor-only grammar ref. It started at
`5b3b035e6286` (the pre-checks envelope), moved to `91024661c7ea`
(grammar #143, the IHO S-158 series-member commit — the colon form
binding the typed capture instead of gluing the opaque `158:NNN`
number, the draft-era spellings binding `part`), then to
`51f5c4b21a88` (grammar #148, the S-158 member-facet rename
`checks_for` -> `product`, mirroring the gem's rename round at pubid
81b78688 / #783) and now sits at `4ceffc7637d0` (grammar #149, the
B/C series joining the MRN-guidance emission — the bathy/cb type
codes bound beside spec/per/reg, mirroring the gem's B/C round at
pubid fe2b8b1f/c3ff8636 — `grammar_ref_iho` in `/pins.yaml`). Baked at
parsanol 1.5.1.0, artifact edition 2; byte-identical to the gem's
`data/parg/iho.json` provenance twin at the same commit. The flavor
(`crates/pubid-core/src/iho.rs`) mirrors the landed gem reference (the
bathy/cb MRN codes for the B/C series — every series emits the
guidance form and the legacy `urn:iho:` emission is dead; the renamed
`Bathymetric`/`CapacityBuilding` kinds with the
`pubid:iho:bathymetric` / `pubid:iho:capacity_building` `_type` tags,
the pre-rename `pubid:iho:bibliographic` /
`pubid:iho:circular-letter` wire names staying decode-only; the
marker-form trailing atoms, the product member model and the
product_face spelling model; the pre-rename `checks-` pubid-URN atom
stays decodable, never emitted). Its testsuite corpus slice is
vendored at its own round freeze (`testsuite_ref_iho` — see the
fixtures VENDORED_FROM.md).

The `iala` envelope comes from a flavor-only grammar ref (`c1a11bf1e54f`,
pubid-grammar main: the IALA S-100-family product-specification commit,
mirroring the gem's round at pubid a0f8e64f / 2.0.53, which rides on
the iala slug hand-off at grammar 4f5208b — `grammar_ref_iala` in
`/pins.yaml`). Grammar 0.2.0: the `slug_identifier` alternative for the
codeless publications of gem #772, LAST in the ordered choice so every
typed code keeps priority (a typed code starts upper-case, a slug
lower-case or with a digit, and the first slug run must not look like a
code), and the `s100_identifier` / `s100_annex_identifier` forms for
the IHO-granted S-201..S-299 range of gem #777 — the grant bounds the
grammar itself (`(!"200" ("2" digit digit))`), the bare designation
face carries no publisher token, and the annex letters take the
sub-numbered `ANNEX B2` shape. Baked at parsanol 1.5.1.0, artifact
edition 2. The flavor (`crates/pubid-core/src/iala.rs`) is ported
against the landed gem reference (pubid a604fc07): the typed series
with the class-driven zero-pad widths, the S-2xx product
specifications with the MRN `s-2xx` codes, the slug publications with
`to_urn = nil`, and the official R1023/G1143 MRN scheme
(`urn:mrn:iala:pub:<code>[:annex[-<letter>]][:ed<edition>][:<lang>]`).
Its testsuite corpus slice is vendored at its own round freeze
(`testsuite_ref_iala`, 6179c23b117d — see the fixtures
VENDORED_FROM.md).

The `iec` envelope was byte-copied from the pinned `grammar_ref`
(`dcd67cb`) — the same bytes as the gem's `data/parg/iec.json` at the
consolidated-chains round (pubid 95d81717 / PR #795): the consolidated
chain grammar is in the envelope, and gem #788 needed no grammar
change and no rebake. Vendored for the consolidated-chain flavor
(`crates/pubid-core/src/iec.rs`, gem pubid#788): the flavor mirrors the
chain composition, the URN/MR surfaces and the algebra over the
attested chain faces; it is not registered in the conformance runner
yet (the full-flavor port and its corpus slice follow), so the smoke
reports it as vendored-not-ported — no ground truth, no invented
fixture.

The `iec` envelope now comes from its own flavor-only pin
(`grammar_ref_iec`). It started at `715a9c581f50` (grammar #184, the
title-bearing publications face for pubid#830: the
`title_bearing_identifier` alternative — "IEC White Paper AI:2018",
"IEC Trend Report Smart Standards:2023", "IEC Technology Report
IoT:WSN:2014", "IEC Technology and Market Outlook Paper MSWtE:2023" —
a free-text title where every other form carries a number; the `title`
binding; the "Technology and Market Outlook Paper" typed-stage row,
self-test 54/54) and now sits at `ad64d52e4a59` (grammar #188, the
flywheel gap faces for the pubid#830-series round, testsuite#134,
rebased onto grammar main — the branch commit `977a471` was superseded
by the rebase): the ACEE and WT committee/system publisher tokens join
the sole-publisher prefixes ahead of bare IEC ("IEC ACEE 01:2018",
"IEC WT 01:2001 ED1"), the database marker rides after the edition on
the Webstore's database faces ("IEC 61355 ED0 DB", "IEC 61360-4 ED3
DB", "IEC 62474 ED0 DB"), a sheet face carries its own edition ("IEC
TS 60695-2-4/2:1994 ED1"), and a supplement's third part admits the
Webstore's colon spelling before the edition ("IEC
61788-7:2006/FRAGF: ED2") at both depths. No new captures, so only the
artifact moves: re-baked at parsanol 1.5.1.0, artifact edition 2,
self-test 70/70 under the locked `parsanol = "0.20"` runtime. It
replaced the `715a9c5` bytes (file sha256 `8e799e34...`, internal
checksum `sha256:280b4ddf...`; the new internal checksum is
`sha256:b1df44ad...`). The pin is flavor-only like the wmo/iho/iala
ones: the span since `dcd67cb` carries other flavors' own rounds, which
this repository does not vendor from here. The flavor reads the face:
the title IS the designation's number slot, bound whole, and the four
type tokens are the White Paper / Societal and Technology Trend Report
/ Technology Report / Technology and Market Outlook Paper kinds; the
gap faces ride the existing capture set (publisher, number_with_part,
date, edition, database, sheet_number, sheet_year, the supplement
parts), so `crates/pubid-core/src/iec.rs` needed no code change for
this round.
