# Vendored artifact provenance

> **Latest re-vendor:** the envelopes are byte-copied from
> `pubid/pubid-grammar@faeb435c02066e057aa897f707fd24fb27701b2d`,
> `artifacts/<flavor>.json` (the `grammar_ref` pin), after the bsi_pfs
> PFS round (pubid-grammar#222): only `bsi_pfs.json` moved — its envelope
> is NEW (compiled from the #190 `definitions/bsi.pfs` surfaces: the
> AddendumDocument wrapper, `BSI Flex`, the Index and TestMethod select
> faces, the `AMD` keyword-suffix supplements, the reaffirmation marker on
> the wrapper, the spaced adopted-chain folds, the `IWA` / `CISPR TR`
> adopted leads, the print-code / supplement-code / widened-part BS faces
> and the plain-string edition column; checksum
> `sha256:33166021d02708a05f6d7b0e2df37b3332c4241d17833183f3280f389358a7a6`)
> — and the other 58 envelopes are byte-identical to the previous pin.
> The table below is refreshed to the pinned files.


The `*.json` envelopes in this directory are byte-copied from
`pubid/pubid-grammar@1c8dc6ca350a454a087df959d31105c299e381ea`,
`artifacts/<flavor>.json` (see `/pins.yaml`, `grammar_ref`). All
envelopes come from that one grammar main snapshot (grammar #201 — the
BSI Tranche A round: the `bsi` artifact re-bake with the catalogue
faces — the `BS 1000[64]:1984` iterations, the `/K` supplement codes,
the print codes, the revisions, the dotted parts, the CECC two-number
forms, the addendum / word-supplement documents, the bundles, the
reaffirmations and the `BSI Flex` version/month forms), after #198 the
CEN tail facets of the `cen_pfs` definition, #197 the PFS generator's
implicit IEC adoption printed-face facet, #196 the IEC doubled
copublisher slash round, #195 the SAE wave-4 faces and #194 the
CENELEC interpretation-sheet/FprAB + nema round. At this ref only
`bsi.json` differs from the previous pin (ef9ae519, #198) — the bsi
envelope is NEW (the bsi port, pubid-rs#50); every other envelope is
byte-identical. The `asme`, `jcgm`, `omg`, `sae` and `astm` envelopes
were already on that snapshot: those ports (pubid-rs#50) vendor them at
the unchanged pin.

One envelope is NOT from that snapshot: `asd_stan.json` is a byte copy
of `artifacts/asd_stan.json` at its own flavor-only pin
`grammar_ref_asd_stan` (`pubid/pubid-grammar@1c2c4ac31699c468eb661e762526a23e8ea94ea4`),
because the envelope postdates the `grammar_ref` pin (it landed with the
AIA grammar at d1f126c and rides with other flavors' own rebakes). CI
gates it against a checkout of that ref.

A second envelope is not from that snapshot either, for the same reason:
`aia.json` is a byte copy of `artifacts/aia.json` at its own flavor-only
pin `grammar_ref_aia` (`pubid/pubid-grammar@1c2c4ac31699c468eb661e762526a23e8ea94ea4`
today — the same commit the asd_stan pin names, read separately so
either pin can move on its own). The envelope landed at d1f126c with the
asd_stan one and is unchanged since; CI gates it against its own
checkout.

| flavor | sha256 (file) |
| ------ | ------------- |
| adobe | `bbe16cb1ac23cc17c743c7fe6c2b84e85e663cd5f84a33355b7cd3126784d142` |
| aia | `55669a7aef4599f1476d4acaf607efc6c0ccc708ce4dbd49314e2fd9549c3fc6` |
| amca | `1d91fa2272093e381f5ee181982f2c3392e24f7bd67afdf1cc167044f022f519` |
| ansi | `90feedfaada002fc0c70ebab2790c74da4767e13f6216d764e455f6fe5848d5a` |
| api | `505eeec565758b13ed1c85995ef7b36fd4e1d7944f4a26800f7ace2463ea1dc4` |
| asme | `c345907cafc968ba222761a865f00d81e42c534045caa185f09ba0acb3eef196` |
| astm | `0b25830b6b2c1ff88057d2a7a7e659fc170e493ecd9294b7d8a0f8ac6905e2ee` |
| arxiv | `4141a4489eff22ed82e64c46ab3d7b444fa694c75e53b622c6ee7b428ca20c31` |
| ashrae | `ffda04cd27bba412948c03017335fd88a8484fbce73ab91a051e7756372c2aa8` |
| asd_stan | `bdeb6aa2cc260e92298d74397f5211386b12957918660b4f42c1476f227e127e` |
| bsi | `be99805ee5182b5bc9546438027de68105f109e7e1fdf887a27b02a20f7376d0` |
| bipm | `1d05fe3efc55d796ccb929a0cadafa77679469a3152ab4cd0074d42b99e82f0c` |
| bsi_pfs | `4cc4ffd74cc0fb9641e5c98e600566f483db75716db2b7d1c1cee98353b7e2b0` |
| calconnect_pfs | `c7dc1a203d4012a43c001dba32b49858f9a9473063f497f94e503c697648c9a7` |
| calconnect | `39dc5ab533aa941e6dd11885c0f6ad2f8eec71ec8312a99ff62bb8315615992e` |
| ccsds | `b378059148e23ec1404e7143245f2cc775b8c6e5173c02b5fa367596a039b55a` |
| cen_cenelec | `dbd03897f56d29f42632300dde0523b0468ef8013d65eff6c86380b629e074d9` |
| cen_pfs | `b3bde572a8375fdec6122ab28db36cafdd431e17000a7ba9473372b29111443b` |
| csa | `3c8f16054f2c5893ca3370119f9f22e00029a087071942a81f84fc6d741bba7b` |
| cie | `ab2beeb486ae317aafbf3e224d1428bc73efeccefc3463f112969ef926e3e84` |
| doi | `448dba29b6222e87d41da3a06ae2cc23702822ff25a34dcece2b8215268efd6b` |
| doi_pfs | `a9131d620659403a4ef7f1ac3c11c5d2b81dcafeac26265d07a350db2b731be9` |
| ecma | `c00b04261a47f398fcd8596a1610587b39d57b00bc06b49e718e8131c75472ad` |
| etsi | `b0b4d7409cfbfd2112504ddd694272627cb554b32341c5c3bbfa151485e6d8fe` |
| etsi_pfs | `6c75bc61d61a3909fcea629a4dee3a65b24d9221cb985d02d34ed9f87e91e47a` |
| easc | `295b0f476f887df12edbf8b756ddf0f05d060660d5cef7984c02d9e801f1e327` |
| eu | `451aebe27c5f41859237adc45681cc98ab9e570cb63b989dadfb8053b7ec870d` |
| evs | `f85e9b1496cca980e4fb11cbdafad1ef3b6b12c5d05a85284a841c64086b6b9a` |
| gb | `f120b1bf00ed2f96c81f727c6955d1f9f8567f0a1d8934599d579e73ad23361e` |
| gost | `830f339aa340cb2bf02687bc3d50a07a9f2946012f4f26aa7231080993b4ae50` |
| iala | `6631e5e2e6cb9059c18778a1b8063e4b091591104e3f08e3daa602d8aadfe123` |
| iana | `4eed6e4bc7585958653ac12df6395099a30126e259b54a1c70f88e1ca5f4aed0` |
| iec | `5c152c170d97169b46229ec9ba807c2456b213f5658eeb258d9df3819f6cc5db` |
| ietf | `ed459ebebc336daf1af9e1b9ae0f27f19c873ad00fe994165f9920d7de957825` |
| idf | `f5a6b9e241c8a5fa278dbe0b0f8be09ebb384aaee0459bba308c544103e1856f` |
| ieee | `0d77f2a23953f6964461b416f0f56c07fbf96c405bdb372d30e1508898a4968e` |
| iho | `2f61c05dd5b009288f33c327dd119dc8f8f447d484d54f1ab233c572b940fddb` |
| iso | `7d5515b0290decc8587fb6fbfbe278c9e4e323669ee1a51bc2ee71dbc3b48a96` |
| itu | `aee73ef0599b2b01139df8418b25aa7082b708e92a94c1b22d616ca4f5d9c62c` |
| ire | `c5ce8862b73036a3bbee88c07dfbb7155e8e9a91e43a96907bd850456fa9f05f` |
| isbn | `689da0c5fef122b99f1b5d6c02339e46c9443590b9ec9b6ce81ff1b9300e73a0` |
| jcgm | `81e20a59a6f9245ba39b8b27e0a6d6f02ceb5e0e864c8f7c099862bb806d62ff` |
| jis | `e06886e29d8b73b9492bc6d6146d8160485604568059c288c6fdfe9339c2a591` |
| nema | `36e718cbe8c307912c8c5cdfdb0fecec82c5a6a2afc3032344e7f49368e2d516` |
| nesc | `a5e97216ce732f27ed44a60e2430a47316c53ebecbcd0ff52615d400819d433a` |
| nist | `867f42b1fdf08dc4a1126fa4f4511cfa01294ee77f3b041ccc5439a8dd511a02` |
| oasis | `717fcfd6a61fc56c5f0dd33c181536e07e9bc16a511b415160af859bdea84cc5` |
| ogc | `dc64972f391f51a537af35315c1954142e81c9b2810734745a92415576f3e3e9` |
| omg | `8d439ce0f77d98a408a6a8e824d5752f9715575a4fbe74a2269f18507f3e773d` |
| oiml | `991ca14132143fe795514d7ca089bac6461fd12883f31503b2225b1a089d3f38` |
| sae | `0ec3741ec6687ec5ae8a5177fb1ee041164a644946833a887585fdfb31ebabef` |
| tgpp | `8853d07131d9efddbcf93fec04461c36fb6dcb6ca7bc012f2b873771ac9b5e52` |
| plateau | `1ab98d21716e79a656fa055e920439285b78ed76076ce52ebbf2d3de2c7f9cd6` |
| un | `d201ee6387c0d45f84f18cb995a669d6d0f2d32a0b63f1627173623b0344c88a` |
| w3c | `38fe8a4edcfa43b2f4d64f04187abaf40666439d7e1ad437ca3d1e3cdd8b6264` |
| wmo | `b8c08b293b8f33d68a044c1672c5930f7015d02e29f4b5b2a1d7148971b79f2c` |
| xsf | `b97d3fae6aebef1996c0e98c30d696ad7d6dabc5be9a8f6c9036bd8289e7aaf3` |
| aami | `3311ca24b29e2fde4d427f0b917a96cef53e510228f7a7aa0c302805f65a38d2` |
| cie | `ab2beeb486ae317aafbf3e224d14208bc73efeccefc3463f112969ef926e3e84` |
| ul | `2cdf1baaa251d02ae28e7a7db0f3c4618b91992ac67c17c2ea14abda1d7c66c7` |

Notes:

- `doi_pfs` is the PFS-compiled twin of the coded `doi` flavor
  (pubid/pubid-rs#50): its envelope is the compiler output of
  pubid-grammar's `definitions/doi.pfs`, byte-copied at the same
  `grammar_ref` (the twin's own `tests/doi_pfs` slice gates it — the
  twin reuses the coded `doi` identity, so `to_hash`, the human and the
  URN are the coded flavor's own bytes).
- `cen_pfs` is the next PFS-compiled twin (pubid/pubid-rs#50): the
  compiler output of pubid-grammar's `definitions/cen.pfs`, byte-copied
  at the same `grammar_ref` (gated by its own `tests/cen_pfs` slice —
  the twin builds the coded `cen_cenelec` identity and reuses the coded
  flavor's renderers, so only the bound wire map and the builder that
  reads it differ).
- `calconnect_pfs` is the next PFS-compiled twin (pubid/pubid-rs#50): the
  compiler output of pubid-grammar's `definitions/calconnect.pfs`,
  byte-copied at the same `grammar_ref` (gated by its own
  `tests/calconnect_pfs` slice — the crate carries no coded `calconnect`,
  so this twin is the scheme's identity model).
- `bsi_pfs` is the next PFS-compiled twin (pubid/pubid-rs#50): the
  compiler output of pubid-grammar's `definitions/bsi.pfs`, byte-copied
  at the same `grammar_ref` (gated by its own `tests/bsi_pfs` slice —
  the twin builds the coded `bsi` identity over its own flat bound map,
  the designation tokens and the adopted-base dispatch).
- `etsi_pfs` is the fifth and last PFS-compiled twin (pubid/pubid-rs#50):
  the compiler output of pubid-grammar's `definitions/etsi.pfs`,
  byte-copied at the same `grammar_ref` (gated by its own
  `tests/etsi_pfs` slice — the twin builds the coded `etsi` identity
  over the compiled bound map).
- `adobe` is vendored-only: no ported flavor and no conformance ground
  truth; carried for the drift gate.
- `iec` is ported as the scoped surface (no corpus gate — its module
  tests carry the gate); the other slices are byte copies of testsuite
  main.
- `iso` is the flavor-parity port (pubid/pubid-rs#50): its envelope is
  a byte copy of `artifacts/iso.json` at the same `grammar_ref`
  snapshot (grammar main ef9ae519).
- `ieee` is the flavor-parity port that followed (pubid/pubid-rs#50):
  its envelope is a byte copy of `artifacts/ieee.json` at the same
  `grammar_ref` snapshot (grammar main ef9ae519). The envelope bakes
  the `aiee` / `ire` / `nesc` sub-grammars beside the default
  `identifier` entry (their `use` imports merge at bake time), so the
  one artifact is the whole ieee grammar; the `ire` and `nesc`
  envelopes beside it are the standalone flavors' own.
- `itu` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/itu.json` at the same
  `grammar_ref` snapshot (grammar main ef9ae519). Its single `identifier`
  entry binds the flat captures plus three raw subtrees the flavor layer
  walks itself (`base`, `combined`, `annex_to`), and it carries the
  sector/series/series-code, supplement, annex/appendix, question,
  report/resolution and common-text-twin rules of the reference's
  `lib/pubid/itu/parser.rb`.
- `nist` is the flavor-parity port that followed (pubid/pubid-rs#50):
  its envelope is a byte copy of `artifacts/nist.json` at the same
  `grammar_ref` snapshot (grammar main ef9ae519). The artifact is the PEG
  port of the gem's Parslet `lib/pubid/nist/parser.rb` (`source`); its
  single `identifier` entry binds a flat capture wire — every binding
  path is the capture's own name, `type: raw` marking the nested
  subtrees (`first_number_composite`, `base_portion`,
  `supplement_date_range`, …).
- `bsi` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/bsi.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the BSI Tranche A
  round, pubid-grammar#201). Its single `identifier` entry binds the
  flat catalogue captures (the word-form part expressions, the post-
  number code words, the supplement/print/revision codes, the
  `BSI Flex` version/date forms, the CECC space form, the bracketed
  iterations, the addendum/word-supplement documents, the bundles and
  sets, the `adopted_string` face) the flavor layer casts to the 30
  BSI classes.
- `asme` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/asme.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the flat captures of `lib/pubid/asme/parser.rb`'s PEG port (the
  BPVC subdivision family, the multi-char designators, the PTC/TR
  space-separated numbers, the CSA/API/ISO/ASME-ANS joint publishers,
  the draft years, the reaffirmations, the parenthetical revisions and
  the bracketed notes) plus the two `(raw)` bindings the flavor layer
  walks itself: `designator_code` (the BPVC composite) and
  `reaffirmation` (`{year}`).
- `jcgm` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/jcgm.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the flat string captures of the `lib/pubid/jcgm/parser.rb` PEG
  port (`publisher`, `number`, `gum_number`, `date`, `supp_number`,
  `supp_date`, `languages`, `type_with_stage`): the amendment /
  corrigendum base wrapper capture is dropped at bake time, so the base
  keeps the canonical number/date captures and the supplement layer
  rides as `supp_number` / `supp_date` (the flavor layer rebuilds the
  nested base).
- `omg` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/omg.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the three flat string captures of the `lib/pubid/omg/parser.rb`
  PEG port (`acronym`, `version`, `part`); the beta-label word-boundary
  guards and the acronym charset live in the grammar.
- `sae` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/sae.json` (grammar 0.3.0 — the
  index-gap wave, pubid-grammar#187) at the same `grammar_ref` snapshot.
  Its single `identifier` entry binds the flat string captures of the
  `lib/pubid/sae/builder.rb` segmentation (`type`, `number`, `dash`,
  `tail`, `part`, `part_tail`, `amendment`, `year`, `month`, plus the 0.3.0
  faces `supplement` / `supplement_revision`, `appendix` /
  `appendix_revision`, `material_number` / `material_part` /
  `material_part_revision`, `section`, `project_code`, `mark`, `dot_mark`);
  the family table (the `doc_type` alternatives, their separators and the
  lettered legacy families) is the gem's `Components::Type::TYPES` /
  `LEGACY_TYPES`, mirrored in the flavor layer.
- `astm` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/astm.json` at the same
  `grammar_ref` snapshot (unchanged by the pin move). Its single
  `identifier` entry binds 20 flat string captures — the optional
  `ASTM` publisher, the `A`–`G` standards letter, the `2*digit` year
  (two OR MORE digits, so a 4-digit year passes through the builder's
  2-digit pivot untouched), the `A240/A240M` dual-unit metric flag, the
  sub-year, the parenthesised reapproval, the `e1` / `9TH` edition
  pair, the `-EB` format suffix, the `-SUP` supplement, the `TP`
  designation, the `RR` committee, the data-series suffix / `S`
  subseries / `HOL` marker, the adjunct `designation` with its `-EA` and
  `DVD` markers, and the `type` token that names the class (`RR`, `MNL`,
  `MONO`, `DS`, `WK`, `ADJ`, `TR` and the no-separator `ISO/ASTMTR`) —
  which the flavor layer casts to the 9 ASTM classes.
- `tgpp` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/tgpp.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the flat captures of the `lib/pubid/tgpp/parser.rb` PEG port
  (`type`, `number`, `suffix`, `parts[].part`, `release`, `version`); the
  optional `3GPP ` prefix and the mistyped-separator guard on the release
  live in the grammar. (The Ruby module is `Pubid::Tgpp`; the `_type` and
  URN namespaces spell `3gpp`.)
- `idf` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/idf.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the flat captures of the `lib/pubid/idf/parser.rb` PEG port
  (`publisher`, `number_with_part`, `date`, `stage_iteration`,
  `type_with_stage`, `languages`, `all_parts`) plus the supplement base
  portion under `base_*` names (the bindings cannot nest), and it bakes
  the two typed-stage tables the `alt from_table` rules read
  (`idf_typed_stages`, `idf_typed_stages_supplements`).
- `csa` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/csa.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the flat captures of the `lib/pubid/csa/parser.rb` PEG port
  (`has_publisher`, `code`, `no_notation`, `no_number`, `year`,
  `year_prefix`, `colon_format` / `dash_format`, the reaffirmation pair,
  `series`, `series_prefix`, `series_type`, `cec_part`, the `adoption_*`
  captures of the international-adoption face, `amendment_number`,
  `package_portion`, `plus_separator`, `comma_separator`) and, for a
  bundle or a combined designation, the position-indexed
  `csa_code_part[]` group whose members carry `part_`-prefixed copies of
  the same captures (the edition-2 spelling of the reference's nested
  `first`/`second`/`third` triple). The pre-parse layer the grammar
  cannot see — the `CAN/` and `CAN3-` national wrappers, the `(Rnnnn)`
  peel, the `CONSOLIDATED` marker, the `CEI` → `IEC` spelling, the
  `PACKAGE` split, the dash-year detection and the ISO / IEC hand-off
  for the international adoptions — stays in the flavor module.
- `cie` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/cie.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the raw attribute wire of the `lib/pubid/cie/parser.rb` PEG port
  — `number` / `part` / `iteration` flat, the nested date captures
  (`current_date`, `legacy_date`, `date_then_lang`, `lang_before`,
  `slash_year`) that drive the `style` era, the nested `language_*`
  groups, the `s_prefix` / `d_prefix` markers, and the `_type`-selecting
  captures (`conf_number`, `paper_code`, `copublisher`, `iso_reference`,
  `iec_identifier`, `supplement_number`, `cor_number`, `bundle_number`,
  `bundle_items`) — over which the flavor layer runs the reference's
  builder (one attribute hash narrowed per class).
- `bipm` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/bipm.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds one branch per parse shape — `committee_short`,
  `committee_prefixed`, `committee_long_en`, `committee_bare`,
  `committee_long_fr`, `meeting_en`, `meeting_fr`, `metrologia`,
  `si_brochure`, `si_brochure_variant`, `si_brochure_section`,
  `si_brochure_ordinal_edition`, `si_brochure_bare_edition`, `mep`,
  `guide` — whose nested node carries the leaf captures; the builder
  dispatches on which key arrived and the pre-parse `update_codes` fold
  (`CIPM/2005-06(REV)` → `CIPM 2005-06`) stays in the flavor module.
- `easc` is the flavor-parity port that followed (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/easc.json` at the same
  `grammar_ref` snapshot (grammar main 1c8dc6ca — the envelope predates
  the pin move and is unchanged by it). Its single `identifier` entry
  binds the three flat captures of the surface form — `series` (ПМГ /
  РМГ, or the Latin PMG / RMG), the optional defense `variant` (В / V)
  and `number` with its `year` — which the builder maps onto the two
  classes and the Latin canonical series.
- `calconnect` is the coded port of the scheme whose compiled twin landed
  first (pubid/pubid-rs#50): its envelope is a byte copy of
  `artifacts/calconnect.json` at the same `grammar_ref` snapshot (grammar
  main 1c8dc6ca — the envelope predates the pin move and is unchanged by
  it). Its single `identifier` entry binds the flat captures the code reads
  positionally (`number`, `series`, `year`, `month`, `day`, plus the `slash`
  / `colon` separator tokens) into the SAME identity the twin
  (`calconnect_pfs`) carries, so every row's hash / human / URN is
  byte-identical between the two lanes.
- `asd_stan` is the flavor-parity port that followed (pubid/pubid-rs#50):
  its envelope is a byte copy of `artifacts/asd_stan.json` at its OWN
  flavor-only pin `grammar_ref_asd_stan` (grammar main 1c2c4ac — the
  envelope landed with the AIA grammar at d1f126c and is unchanged since;
  the amca year fix is the head commit), not at `grammar_ref`, which
  predates it. Its single `identifier` entry binds one FLAT capture wire
  — every binding path is the capture's own name — over the four
  ordered-choice faces: the European family (`european_type` dispatching
  `prEN` / `EN` / `TR`, the designator `number` with its dash part, the
  `year` behind its `date_separator`, the `provisional_edition` digits
  and the `corrigendum` marker with its separator and number), the
  S-Series IPS code (`publisher_prefix`, `code_separator`, the
  four-character `number` block, the `spec_letter`), the STE face
  (`ste_marker`, `number`) and the SMS series (`sms_marker`, `number`,
  the dotted `supplement`), plus the shared `issue` face
  (`issue_separator`, `issue_marker`, `issue`). The three type markers
  are parse-only; the flavor layer dispatches the class on which one
  arrived and reads the attributes straight off the bound map. A dash
  before a four-digit run is the number's dash part (the grammar claims
  it before the date face), so the catalogue's `ASD-STAN EN 9100-2018`
  spelling is one number with no year.
- `aia` is the port that followed asd_stan (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/aia.json` at its OWN flavor-only
  pin `grammar_ref_aia` (grammar main 1c2c4ac — the envelope landed at
  d1f126c, the commit the asd_stan envelope landed in, and is unchanged
  since), not at `grammar_ref`, which predates it. Its single
  `identifier` entry binds one FLAT capture wire — every binding path is
  the capture's own name — over the four ordered-choice faces: the NAS
  family (`copublisher`, `series`, `series_separator`, `number`, then the
  `range_end` / `style` / `dash_number` choice and the `revision_marker` +
  `revision` pair), the `MS` military-standard face (the same captures
  behind the `MS` token), the report face (`report_series`, `number`) and
  the specification face (`series`, `number`, `dash_number`). There is NO
  type marker in the wire: the series token is the dispatch (`MS` →
  military standard, `AIA`/`SGC` → specification, a `report_series` →
  report, everything else → part standard), exactly as the reference's
  `Builder#select_class`. `NASM`/`NAM` are tried before `NAS`/`NA` (the
  ordered choice), so the metric `M` never falls to the number, and the
  range face requires leading letters — which is what separates
  `NAS1121-NAS1128` from the dash number of `NAS9300-003`. The
  S-Series IPS codes the AIA site also lists (`S1000D` … `SX000i`) are
  the asd_stan flavor's and are rejected here.
- `ashrae` is the benchmark-parity port (pubid/pubid-rs#50): its
  envelope is a byte copy of `artifacts/ashrae.json` at the
  `grammar_ref` pin. Its single `identifier` entry binds the wrapper-key
  dispatch `Pubid::Ashrae::Builder#build` reads — the seven leaf
  classes' wrapper hashes (`errata_identifier`'s top-level
  `errata_keyword` plus `errata_date`, `interpretation_identifier`,
  `combined_addenda`, `addenda_package`, and the seven addendum
  wrappers) kept raw (the inner-capture hash), over the leaf captures
  (`publisher`, `type`, `code`, `year`, `suffix`, `reaffirmed`,
  `copublisher`, `additional_copublisher`, `addendum_code`,
  `package_description`, the errata date's `month`/`day`/`errata_year`/
  `numeric_date`, `optional_suffixes`). The gem's pre-parse ingestion
  normalization (`Parser.normalize_input`) is Tier-3 preprocessing the
  artifact does not carry, so the flavor mirrors it.
- `oiml` is the benchmark-parity port's second flavor (pubid/pubid-rs#50):
  its envelope is a byte copy of `artifacts/oiml.json` at the
  `grammar_ref` pin. Its single `identifier` entry binds the flat capture
  wire `Pubid::Oiml::Builder#build` dispatches on — the `cs_series` /
  `cs_family` / `cs_separator` / `cs_amendment` certification-system
  captures, the supplement layers (`base` raw plus the `supp_*` /
  `supp2_*` position-scoped names), the `amd_marker` short amendment, and
  the document leaf captures (`publisher`, `type`, `number`, `part`,
  `subpart`, `code_suffix` / `space_suffix`, `year`, `edition`,
  `stage`, `iteration`, `language`, `space_before_lang`,
  `edition_format`, the Bulletin `issue`/`sequence`/`article_id`/
  `volume_roman`/`issue_arabic`). The `A|B` dual-published split runs
  before the grammar, as in the reference.
- Every envelope is artifact edition 2, shape `parsanol-tree/v2`, baked
  at parsanol compiler 1.5.1.0; every envelope here loads and
  self-tests green under the locked `parsanol = "0.20"` runtime.

Refresh by re-copying the files from the new grammar ref and updating
the `grammar_ref` entry in `/pins.yaml` together with this note (the
`asd_stan` envelope moves with `grammar_ref_asd_stan` and the `aia`
envelope with `grammar_ref_aia`, their own pins).
