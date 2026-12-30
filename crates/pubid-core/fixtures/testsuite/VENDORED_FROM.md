# Vendored fixture provenance

> **Latest refresh:** the slices are byte-copied from
> `pubid/pubid-testsuite@cc7b78ce163b16e4901ccbde7376d64e227bf92f`,
> `tests/<flavor>/` (the `testsuite_ref` pin) — the corpus freeze at pubid
> v2.0.106: the 2026-12-29 wave at gem 67bc74fd (the BSI print tails for
> iso, the reseller faces for asme, cen_cenelec, ieee, nist and sae, the
> bare-NA rejection for bsi, and the compiled-twin PFS resyncs bsi_pfs /
> cen_pfs) over the ieee one-shot-normalization freeze at 725f665a/#955.
> Since the previous pin (75414e6, the v2.0.102 freeze) 81 vendored files
> changed across `asme`, `bsi`, `bsi_pfs`, `cen_cenelec`, `cen_pfs`,
> `ieee`, `iso`, `nist` and `sae`, and two new `iso` fixtures
> (`consolidated_identifier.yaml`, `supplement.yaml`) join the slice: every
> other slice here is byte-identical across the refresh, cmp-verified,
> and no vendored slice is off `testsuite_ref`.

The flavor directories beside this note hold the byte-copied
pubid-testsuite corpora (see `/pins.yaml`, `testsuite_ref`). Every
slice was copied from `pubid/pubid-testsuite@75414e6a523129c0575d52148a5089172e85df25`
(`tests/<flavor>/`) — the corpus freeze at pubid v2.0.102: the
eleven-flavour sync at 301049e (amca, api, asme, astm, bsi, bsi_pfs,
csa, iec, sae, plus the NEW `aami` and `ul` corpora) with the 2.0.102
re-sync of api and asme on top. Since the previous pin (c7124a71, #180)
69 vendored files changed across `amca`, `api`, `asme`, `astm`, `bsi`,
`bsi_pfs`, `csa` and `sae`: every other slice here is byte-identical
across the refresh.
NO slice is off `testsuite_ref` any more: the two flavor-only pins the
`asd_stan` and `aia` slices carried (`testsuite_ref_asd_stan` /
`testsuite_ref_aia`, both 1dbf5515) collapsed at this ref, because both
slices are byte-identical between 1dbf5515 and 75414e6 — the shape the
`wmo`, `iho` and `iala` slices took when their bytes collapsed into
`testsuite_ref`.
`nesc` and `ire` are vendored-only (no `tests/<flavor>/` corpus in the
testsuite). The `iso` slice is the flavor-parity port (pubid/pubid-rs#50):
a byte copy of `tests/iso/` at the pinned ref. The `ieee` slice is
the port that followed: a byte copy of `tests/ieee/` (24 files) — its
`_status.yaml` carries the flavor's own ledger state (`clean: false`,
6 documented known mismatches), so the runner reports the flavor as
`ledger`, gating only past that documented ceiling.
The `itu` slice is the third flavor-parity port: a byte copy of
`tests/itu/` (18 files). Its ledger is clean (`clean: true`, no known
mismatches) and it carries no `_negative.yaml`, so every one of its
2,756 rows gates; its `_normalization.yaml` records the four
`ITU-T OB.…` → `ITU OB No. …` spelling normalizations (exporter
metadata, not corpus rows).
The `nist` slice is the port that followed: a byte copy of `tests/nist/` (21
files) — its `_status.yaml` is clean (0 known mismatches), so every
gated row counts.
The `bsi` slice is the port that followed: a byte copy of `tests/bsi/`
(31 files — 27 class fixtures, `_negative.yaml`, `_status.yaml`, plus
the exporter's `_debt.yaml` / `_normalization.yaml` metadata) at this
ref — its `_status.yaml` is clean (0 known mismatches), so all 1,644
gated rows and the 57 negatives gate.
The `asme` slice is the port that followed: a byte copy of `tests/asme/`
(3 files — the single `standard.yaml` class fixture, `_status.yaml`, plus
the exporter's `_normalization.yaml` metadata) at the same ref — its
`_status.yaml` is clean (0 known mismatches) and it carries no
`_negative.yaml`, so all 958 gated rows count. The `_normalization.yaml`
records the spelling normalizations the corpus re-export attests (the
BPVC Section/Division spelling and the dash subdivision → the dotted
catalogue designation (`ASME BPVC Section VIII Div. 1:2023` →
`ASME BPVC.VIII.1-2023`), the space-separated `ASME PTC n` → `ASME PTCn`
joins, the `ASME V V n` → `ASME V&Vn` fold, the `(SPANISH)-year` →
`year (SPANISH)` reorder, the `Proposed revision of` → `Revision of`
fold and the `…/ASME …` → `… /ASME …` space; exporter metadata, not
corpus rows).
The `jcgm` slice is the port that followed: a byte copy of `tests/jcgm/`
(7 files — the five class fixtures `guide`, `gum_guide`, `meeting`,
`amendment`, `corrigendum`, `_status.yaml`, plus the exporter's
`_normalization.yaml` metadata) at the same ref — its `_status.yaml` is
clean (0 known mismatches) and it carries no `_negative.yaml`, so all 31
gated rows count. The `_normalization.yaml` records the two dotted
supplement spellings the corpus attests as normalizing pairs
(`JCGM 100:2008/Amd.1:2026` → `…/Amd 1:2026`,
`JCGM 101:2008/Cor.1:2009` → `…/Cor 1:2009`; exporter metadata, not
corpus rows — the aliases ride on their class fixtures).
The `omg` slice is the port that followed: a byte copy of `tests/omg/`
(3 files — the single `specification.yaml` class fixture (21 rows),
`_negative.yaml` (5 rows), `_status.yaml`) at the same ref — its
`_status.yaml` is clean (0 known mismatches), so all 21 gated rows and
the 5 negatives gate.
The `sae` slice is the port that followed: a byte copy of `tests/sae/`
(4 files — the single `identifier.yaml` class fixture (53 rows),
`_negative.yaml` (3 rows), `_status.yaml`, plus the exporter's
`_normalization.yaml` metadata) at the same ref — its `_status.yaml` is
clean (0 known mismatches), so all 53 gated rows and the 3 negatives
gate. The `_normalization.yaml` records the spelling normalizations
the corpus attests (the glued numeric series `SAE1007A` → `SAE SAE1007A`,
the joint ANSI Z26.1 spelling `SAEJ3097/ANSIZ26.1_202604` →
`SAE J3097Z26_202604`, the welded publisher marks, the family-token
spaces (`SAE AMS DTL 22499B:2018` → `SAE AMS-DTL-22499B:2018`), the
hyphen-free DOI spellings `SAE AMSQQA250/4B` → `SAE AMS-QQ-A-250/4B`,
`SAE EIA649_1A` → `SAE EIA-649-1A`, `SAE AMSSTD595` → `SAE AMS-STD-595`
and `SAE J 3016` → `SAE J3016`; exporter metadata, not corpus rows).
The `astm` slice is the port that followed: a byte copy of `tests/astm/`
(11 files — the 9 class fixtures `adjunct`, `data_series`,
`iso_dual_published`, `manual`, `monograph`, `research_report`,
`standard`, `technical_report`, `work_in_progress`, plus `_status.yaml`
and the exporter's `_normalization.yaml` metadata) at the same ref — its
`_status.yaml` is clean (0 known mismatches) and it carries no
`_negative.yaml`, so all 248 gated rows and the 12 aliases count. The
`_normalization.yaml` records the 12 spelling normalizations the corpus
re-export attests (the publisher-less adjunct and technical-report faces
`ASTM ADJF3504-EA` → `ADJF3504-EA` and `ASTM TR1-EB` → `TR1-EB`, the
data-series subseries join `ASTM DS55S1-EB` → `ASTM DS55S-S1-EB`, and
the two trailing ` # …` comments the grammar consumes unbound).
The `tgpp` slice is the port that followed: a byte copy of `tests/tgpp/`
(3 files — the two class fixtures `technical_report` (12 rows) and
`technical_specification` (20 rows), plus `_status.yaml`) at the same ref
— its `_status.yaml` is clean (0 known mismatches) and it carries no
`_negative.yaml`, so all 32 gated rows count.
The `idf` slice is the port that followed: a byte copy of `tests/idf/`
(9 files — the five class fixtures `international_standard` (44 rows),
`reviewed_method` (25), `amendment` (6), `corrigendum` (1), `all_parts`
(1), `_negative.yaml` (9 rows), `_status.yaml`, plus the exporter's
`_debt.yaml` / `_normalization.yaml` metadata) at the same ref — its
`_status.yaml` is clean (0 known mismatches), so all 77 gated rows and
the 9 negatives gate. The `_normalization.yaml` records the 50 spelling
normalizations the corpus attests (the space-separated stage words
`IDF PWI 150:2023` → `IDF/PWI 150:2023`, `IDF RM 254:2022` →
`IDF/RM 254:2022`; the spaced supplement separator `… / AMD 1:2023` →
`…/AMD 1:2023`; the glued `AMD1` → `AMD 1`; the dated all-parts form
`IDF 146:2003 (all parts)` → `IDF 146 (all parts)`; exporter metadata,
not corpus rows — the aliases ride on their class fixtures).
The `doi_pfs` slice is the PFS-compiled-twin port (pubid/pubid-rs#50): a
byte copy of `tests/doi_pfs/` (3 files — the single `resource.yaml` class
fixture, `_negative.yaml`, `_status.yaml`) at the same ref — its
`_status.yaml` is clean (0 known mismatches, 0 unabsorbed debt), so all 3
gated rows and the 4 negatives gate. The twin is the coded `doi` scheme's
compiled alias: every row's hash, human and URN is byte-identical with the
coded `doi` slice's (the definition declares the scheme-canonical wire tag
`pubid:doi:resource` and the scheme's URN namespace), so the port reuses the
coded `doi` identity and adds no model of its own.
The `cen_pfs` slice is the next PFS-compiled-twin port (pubid/pubid-rs#50):
a byte copy of `tests/cen_pfs/` (18 files — the 14 class fixtures,
`_negative.yaml` (9 rows), `_status.yaml`, plus the exporter's `_debt.yaml`
/ `_normalization.yaml` metadata; the two metadata files are vendored for
the drift gate and registered nowhere, exactly like `bsi`'s) at the same
ref — its `_status.yaml` is clean (`clean: true`, 0 known mismatches), so
all 201 gated rows and the 9 negatives gate. Every row's hash, human and
URN is byte-identical with a coded `cen_cenelec` row (the definition
declares the scheme's `pubid:cencenelec:` wire tags and the `cen` URN
namespace), so the port builds the coded `cen_cenelec` identity and reuses
the coded renderers; only the bound wire map and the builder that reads it
differ (flat `part`/`part_separator`, the declared type/stage tokens, the
`supplement_kind` run, the adopted-base dispatch). The `_debt.yaml`
records the 18 unabsorbed rows of the coded parent's inventory — the
fail-closed rejection ledger, not corpus rows.
The `calconnect_pfs` slice is the next PFS-compiled-twin port
(pubid/pubid-rs#50): a byte copy of `tests/calconnect_pfs/` (3 files — the
single `standard.yaml` class fixture, `_negative.yaml` (8 rows),
`_status.yaml`) at the same ref — its `_status.yaml` is clean
(`clean: true`, 0 known mismatches, 0 unabsorbed debt), so all 189 gated
rows and the 8 negatives gate. The crate carries no coded `calconnect`
flavor, so this twin is the scheme's identity: the definition declares
`pubid:calconnect:standard` and the `calconnect` URN namespace, and the
model (the series, number and flat publication date) lives in
`crates/pubid-core/src/calconnect_pfs.rs`.
The `etsi_pfs` slice is the fifth and last PFS-compiled-twin port
(pubid/pubid-rs#50): a byte copy of `tests/etsi_pfs/` (4 files — the
`etsi_standard.yaml` class fixture (24,550 rows), `amendment.yaml` (119),
`corrigendum.yaml` (49), `_status.yaml`) at the same ref — its
`_status.yaml` is clean (`clean: true`, 0 known mismatches, 0 unabsorbed
debt) and it carries no `_negative.yaml`, so all 24,718 gated rows count.
Every row's hash, human and URN is byte-identical with a coded `etsi`
row (the definition declares the scheme's `pubid:etsi:` wire tags and the
`etsi` URN namespace), so the twin builds the coded `etsi` identity and
reuses the coded renderers; only the bound wire map differs (the composed
number face binds directly, the `supplement_kind` run binds the bare
face `A` / `C`).
The `bsi_pfs` slice is the fourth PFS-compiled-twin port (pubid/pubid-rs#50):
a byte copy of `tests/bsi_pfs/` (14 files — the 10 class fixtures,
`_negative.yaml` (57 rows), `_status.yaml`, plus the exporter's `_debt.yaml`
/ `_normalization.yaml` metadata vendored for the drift gate only) at the
same ref — its `_status.yaml` is clean (`clean: true`, 0 known mismatches),
so all 873 gated rows and the 57 negatives gate. 872 of the 873 rows are
byte-identical with a coded `bsi` row; the one exception is the standalone
`BS ISO 5593:1997/A1:2007` amendment (the coded flavor models that input
as a consolidated edition, the compiled twin as a bare amendment over the
adopted international standard).

The `csa` slice is the port that followed: a byte copy of `tests/csa/`
(12 files — the seven class fixtures `canadian_adopted` (475 rows),
`standard` (177), `csa_adopted` (100), `cec` (43), `series` (10),
`package` (12), `combined` (8) and `bundled` (5), `_negative.yaml`
(80 rows), `_status.yaml`, plus the exporter's `_debt.yaml` /
`_normalization.yaml` metadata) at the same ref — its `_status.yaml` is
clean (0 known mismatches), so all 830 gated rows and the 80 negatives
gate. The `_normalization.yaml` records the spelling normalizations the
corpus attests (the `(CONSOLIDATED)` marker stripped from the bundled
faces, `NO.` folded into the normalized dash code
(`CAN/CSA-C22.2 NO. 60601-1-6:11 + A1:15 + A2:21` →
`CAN/CSA-C22.2-60601-1-6:11 + A1:15 + A2:21`), the reaffirmation
re-ordered behind the amendment (`… (R2023)/A2:24` → `…/A2:24 (R2023)`);
exporter metadata, not corpus rows — the aliases ride on their class
fixtures).

The `cie` slice is the port that followed: a byte copy of `tests/cie/`
(12 files — the ten class fixtures `standard` (262 rows), `conference`
(45), `joint_published` (23), `identical` (16), `proceedings` (11),
`corrigendum` (3), `supplement` (3), `bundle` (1), `dual_published` (1),
`tutorial_bundle` (1), `_status.yaml` (clean, 0 known mismatches) plus
the exporter's `_normalization.yaml` metadata) at the same ref — its
`_status.yaml` is clean and it carries no `_negative.yaml`, so all 366
gated rows gate. The `_normalization.yaml` records the spelling
normalizations the corpus attests (the `/E2007` → `/E:2007` language-year
repair; exporter metadata, not corpus rows — the aliases ride on their
class fixtures).

The `bipm` slice is the port that followed: a byte copy of `tests/bipm/`
(8 files — the six class fixtures `committee_document` (36 rows),
`mep` (24), `meeting` (15), `guide` (12), `si_brochure` (11),
`metrologia_article` (9), `_negative.yaml` (5 rows), `_status.yaml`
(clean, 0 known mismatches)) at the same ref — 107 gated rows, every one
gates.

The `easc` slice is the port that followed: a byte copy of `tests/easc/`
(3 files — the two class fixtures `rmg` (111 rows) and `pmg` (56), plus
`_status.yaml` (clean, 0 known mismatches)) at the same ref — 167 gated
rows and no negatives, so every row gates.

The `calconnect` slice is the coded port that followed: a byte copy of
`tests/calconnect/` (3 files — the single `standard.yaml` class fixture
(189 rows), `_negative.yaml` (8 rows) and a clean `_status.yaml`) at the
same ref. The compiled twin (`calconnect_pfs`) already carried this
scheme's identity, so the coded lane reuses it and every row's hash /
human / URN is byte-identical with the twin's.

The `asd_stan` slice is the port that followed: a byte copy of
`tests/asd_stan/` (7 files — the six class fixtures
`proposed_european_standard` (111 rows), `ips_specification` (14),
`european_standard` (6), `technical_report` (4),
`safety_management_standard` (4), `simplified_technical_english` (3), plus
a clean `_status.yaml`). It landed at its own flavor-only pin
(`testsuite_ref_asd_stan`, the asd_stan corpus freeze at 1dbf5515),
because its corpus postdated the pin — the shape the wmo, iho and iala
slices had before their bytes collapsed into `testsuite_ref`. The slice is
byte-identical between 1dbf5515 and 75414e6, so that pin collapsed and the
generic gate reads it at `testsuite_ref` again. 142 gated rows and no
`_negative.yaml`, so every row gates.

The `aia` slice is the port that followed: a byte copy of `tests/aia/`
(5 files — the four class fixtures `part_standard` (268 rows),
`military_standard` (3), `specification` (2), `report` (1), plus a clean
`_status.yaml`). It carried its own flavor-only pin (`testsuite_ref_aia`,
the aia corpus freeze) for the reason the asd_stan slice did; that pin
collapsed with it, at the same ref. 274 gated rows and no
`_negative.yaml`, so every row gates.

The `ashrae` slice joined with the benchmark-parity round: a byte copy of
`tests/ashrae/` at `testsuite_ref` (10 files — the seven class fixtures
`standard`, `guideline`, `addendum`, `combined_addenda`, `errata`,
`interpretation`, `addenda_package`, a clean `_status.yaml`, plus the
exporter's `_debt.yaml` / `_normalization.yaml` metadata). 2,178 gated
rows (3,657 parses incl. the aliases) and no `_negative.yaml`, so every
row gates.

The `oiml` slice joined in the same round: a byte copy of `tests/oiml/`
at the same ref (14 files — the eleven class fixtures `recommendation`
(41), `document` (11), `basic_publication` (6), `certification_system`
(6), `vocabulary` (6), `amendment` (6), `guide` (4), `annex` (3),
`expert_report` (3), `dual_published` (2), `seminar_report` (2),
`_negative.yaml` (5), `_status.yaml`, plus the exporter's
`_normalization.yaml` metadata). 90 gated rows plus 5 negatives gate.

The `aami` slice joined at this ref, when its corpus landed (pubid#921,
the v2.0.102 freeze): a byte copy of `tests/aami/` (3 files — the single
`standard.yaml` class fixture (69 rows), `_negative.yaml` (10 rows) and a
clean `_status.yaml`). The port predated the corpus.

The `ul` slice joined in the same round (pubid#930): a byte copy of
`tests/ul/` (3 files — the single `standard.yaml` class fixture (12 rows),
`_negative.yaml` (4 rows) and a clean `_status.yaml`).

The `adobe` slice joined with the benchmark-parity round: a byte copy of
`tests/adobe/` at `testsuite_ref` (the tech notes and the clean status
gate; `_normalization.yaml` is exporter metadata).

The slices make the conformance runs self-contained (`cargo test` needs
no network). CI additionally runs the conformance binary against a full
clone of the testsuite at the pinned ref, and fails the build when any
file drifts from that ref.

File sha256s at the pinned ref:

- adobe:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `tech_note.yaml` sha256 80659809090d146de6b3032ec17197fad9674265b4ebc1e2cff0806ae94e6574
- amca:
  - `_negative.yaml` sha256 efd708c9aacbc63ac248d88ae71330605b9b4c691778d5eba32f30672b1961aa
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `interpretation.yaml` sha256 c45d4ce4da466decf71d0ddd74c3dc736520176b653c8e222ab30089d8517cc2
  - `publication.yaml` sha256 d82164ee15f6e70b77273103987732087ae5781352758881ba6f9fadaf266722
  - `standard.yaml` sha256 c6beabc16208817c2ae7e6d593d0a47a8aae54f1879f1eb80c122d80ca9221a5
- ansi:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 eb3ab698238014348a2e86a139a820b195ef711780e89b6c9ea2fbbdc3159ebd
- api:
  - `_status.yaml` sha256 79e2d1600ebd9999276ed01f583af310fcc47b403c76fd0a89e9b3185dff92dd
  - `bulletin.yaml` sha256 44e01c0742a95625a6baed6d329a2913a565f135c616cb5ce674850cee4d0d66
  - `continuous_operations_standard.yaml` sha256 3cb7da5ac1042844ba51df890c53bd806be46b628fd414df3699956fdde6b2ab
  - `mpms.yaml` sha256 0da49c3bb3ecd080cae7e6d0c18b7693d1429317fca2fe0cd86877036f420ff2
  - `publication.yaml` sha256 12724368d29436a7fc7b6b8ee8b6e8fafea7907197d1f173ac620ebef9d97e8e
  - `recommended_practice.yaml` sha256 9c5a7ff875623a6d67dd3943c456994473d70e2c63f699ddebab9c70b927cde6
  - `specification.yaml` sha256 74de04d7e9f768cef37e78c023ea1d87d43e8107f8abebf8f0b1c53d48878b7c
  - `standard.yaml` sha256 bab02046ea58c707b1f4e16f99136e226a3809903f6a2688052faa3cff5a53dd
  - `technical_report.yaml` sha256 a0f06ced42def9d0799e97c02a2bfa3d09088522ee3f54c7ecedf6e0b4d69a54
  - `typeless_standard.yaml` sha256 e3b0918b6d0dde45d41bb79094d968bc4c5e4c315df901f3e2cea0b466fcabb4
- arxiv:
  - `_negative.yaml` sha256 33259bc818f41ea3650bdf26565ae8694a34c096ec30c7fadc32f44042b209fd
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `eprint.yaml` sha256 65041d54df527948f3d9b1853ecefaffb96893de2a13113c830ebb37cb5609b1
- aia:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `military_standard.yaml` sha256 5d90dca017304b19a69bcb2ac3c65f3fe39a380032561c16f99101079bf62d84
  - `part_standard.yaml` sha256 16b0e987784c76e3cde5f29dced4799837d63fe5a736a2f65278800ca5dd676e
  - `report.yaml` sha256 e2b632e16075d7282a32256a2701bf4b67a28dc4818c5ae7b784719af46e5905
  - `specification.yaml` sha256 55c4ce9a4e03788fb245bef851f4bc90bf675b70e6edd289467c0ad17478b3cf
- asd_stan:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `european_standard.yaml` sha256 cc4323b566004d37df772ff6d96ab7ee1f2f65b35697bfe46dd8ef135a5f9ae7
  - `ips_specification.yaml` sha256 1cdfe293fee0787db617325fe7278891401737deabf6a3c8498c95e1fccaac39
  - `proposed_european_standard.yaml` sha256 38e2cd192153cf18bde7e39c7be30751b7d1d88a47fbdeedb541c88480857ae2
  - `safety_management_standard.yaml` sha256 d41bcc87543d20b9f1ce5f9283d6712ee69076ed89deeb1d126d6ab6a574084d
  - `simplified_technical_english.yaml` sha256 063e19f4c9a5e4120d25ee46dbc8d37d54198d08debf0fbe4d47def4e39092b2
  - `technical_report.yaml` sha256 b2bf5206d034bff3766d8809a3e9cf01f6630dd58e9483cd3cc4afabf482685e
- ashrae:
  - `_debt.yaml` sha256 3d06514d0dce726c69e591878e3b0af3c28c631daa464ecd77724a0169a12ece
  - `_normalization.yaml` sha256 81f982b827610563e3471a0e5770244491105af49091dda454f5b17ea60cc72b
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `addenda_package.yaml` sha256 c0371dae870620a7d198cf733c95f435ad674124fc5e6a1390880d8fdd05ff4e
  - `addendum.yaml` sha256 5a8d899542238932639520b6ae4782e23449fa972a6542208b2346947bdad342
  - `combined_addenda.yaml` sha256 2a6375edd82c6ad713313e14f6e2aec962b130f6b1d4aa7987fce89f79123c92
  - `errata.yaml` sha256 a55be4cd8bbdc874016b640ecdd1e1f4cce323b3438c2d3623bb6ff4657924c7
  - `guideline.yaml` sha256 415eeef1d5f6a30026462d1eda2e294e4c14c90e1f70a68f6661b04fa7322050
  - `interpretation.yaml` sha256 88b1baf42b7513b293e8785d6f51190c65e81863d48fec3da73653558725138c
  - `standard.yaml` sha256 e03c5fcc65deeacf570454ec96820c9524a87c824f4ec2ce18504c89fccbbc2e
- asme:
  - `_normalization.yaml` sha256 fa13299d7837ef77509a156305e1ddc4f5e381684d63cee4ade1b21b3ac3f4a1
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 5a0cdb10b4bab1f5464254f45fd11fe2e479f29c06a5176f9ae4eb8787773bfe
- astm:
  - `_normalization.yaml` sha256 d362905bf58c1d68dcab68dee0241098d627e23ead153c0835f6d23e8a236bdb
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `adjunct.yaml` sha256 117df84874477b1ba272a42b04cf5988a37636a86a405acb72df765a2e68fa48
  - `data_series.yaml` sha256 0dd6d3d796f2c545cebeaf415a504e6753542e27a754604d7ac8569fbeac3cec
  - `iso_dual_published.yaml` sha256 6486643ea458a695353952f90d201029118a3141084efa5891e10ef5048514cb
  - `manual.yaml` sha256 530e17c348c1d4ecb107ef781971ff0de758af0037927d84405031ca5fff10f8
  - `monograph.yaml` sha256 1470500d17f959acef3759f58e0e0636fb47898886d65ac100fdcea29e4f37d4
  - `research_report.yaml` sha256 b193e09f21ab7a4db91770c0b5c2cc525ee118ad939c4d90a96037e615028d78
  - `standard.yaml` sha256 e1b162c7f7e80cc4583c04d7f43da307442d32ab25f7d873e933840864472b74
  - `technical_report.yaml` sha256 4ed304dc1754651d7f41097502b4875b7aa889d6b30236d256fede3e4ede0a11
  - `work_in_progress.yaml` sha256 b1cc86eade6d12212ee9393feec73df335a9b4be1a3e028f614ab6e0e4909873
- bsi:
  - `_debt.yaml` sha256 f937b2d816e6e687a3fb1d654fc2dd1aa7d5ac13d65a9201b791af0e285e7c54
  - `_negative.yaml` sha256 6929dea4f7b227dabf8ff713e6350822020dbab4176f502c5f068f8c634437b5
  - `_normalization.yaml` sha256 d3627fb5acd050756180a881afdf24f7afd76ff9f87d47a3cba88361bddc20fe
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `addendum_document.yaml` sha256 5d3e0642cf812612f90dfcaf7f13da1ce081ca6122f94561b60949ec8b424471
  - `adopted_european_norm.yaml` sha256 e32e09089e9ecb48fb50e38f312ac78760bd19c9f85ca443ee3a6073eb29e5c9
  - `adopted_international_standard.yaml` sha256 7115720bba1f214e3ac19453abc8509decc8ad47532299e2c609d6a1a09a53ba
  - `aerospace_standard.yaml` sha256 7bc05d73a4c0f204633382e5532dc0d0527e31cd1064d18e49190aa070e14b0d
  - `british_standard.yaml` sha256 721876f015744e1c8d9f7984aae5f65093beef12edbf79354a3cb7f6b50d2953
  - `bundled_identifier.yaml` sha256 282172bd83a439ede6c190f2fb72f2a75cae474e9f9e632701f3c482c2c90813
  - `committee_document.yaml` sha256 bc729fd5d7c837bc739f21300981d4dc83319f3cd1b5572cf7c4a55429be6a7f
  - `consolidated_identifier.yaml` sha256 d56e79086d1dfd12f0444825b2b49e4b8ae55dd770dcb08d38f8033ea74072dc
  - `detailed_specification.yaml` sha256 4f7292ef67b5d554f1d5bbb7be2a449d5533efad472c4461ee2881916d7be5f1
  - `disc.yaml` sha256 4c52b24f38e256a7f9ea1862590ec27fda7c29905cc9664cd4f0e517e561029d
  - `draft_document.yaml` sha256 606903b8c6b0de520bb74f89bede8a9f5d5be405cecd6b275d4a296279c61c3d
  - `expert_commentary.yaml` sha256 fdfcf197bfb1167d498d69a3fb82687604c95374999efc313a9faa8450197988
  - `explanatory_supplement.yaml` sha256 6733a336f5aeb13159b98d8237d72ff24e1f2f432c7ffec25870ac3cde137ad0
  - `flex.yaml` sha256 95937e8c1d69b7a5e13cfe0daffcdb4ad689fede133bfa1f78619295accd0565
  - `index.yaml` sha256 7295718f5573d7bc4488fe3d87df39d0ca81781fc1d1766c2f5a1048bdaa2b09
  - `method.yaml` sha256 6228a1c0541a5bea69376a38807a6fa0cc00c06341bf058176eff355d63ca701
  - `national_annex.yaml` sha256 0c5b6914bf25fbe458914cd57b0c43aa8730fb67b3d12ca93ede66bb818a547f
  - `publicly_available_specification.yaml` sha256 c5cee6117819becfd7db36177f9cabd5c123149893f0c92a1a74805f162f9d39
  - `published_document.yaml` sha256 ab0f1a394f7a07aa3dbe929057e23b0b0fb7c4dec2f1d11dd0118d13d016e9bd
  - `section.yaml` sha256 1f85824eddd198e36b7aa94973218b2fedaf978477439c7fe34624077b6611a5
  - `set.yaml` sha256 12aad5394d5ba9db522d31a996f46c8a446c5e1d7bd702709b56b6c6cd70d62b
  - `standalone_amendment.yaml` sha256 16321d4061c2595599e0d38c490257e7afe1dbc5e015c37d8389eba60e9de6ee
  - `supplement_document.yaml` sha256 699674f0a5f71bdeff2fdf875434e81370aa5e409b368ac95e6d36a04f40a644
  - `supplementary_index.yaml` sha256 0fd71dd57b58fe83f350806fe843432873bab564d601f3469110edf9fc6d6615
  - `technical_specification.yaml` sha256 c1d6d4796e95075da49d28c159ebb059cc0e1a15675877aacf900e7fc132888c
  - `test_method.yaml` sha256 b06a7ec4133183e1bd3db916605757ec5f99231731d7edd50273a8146cb5f709
  - `value_added_publication.yaml` sha256 a274d904f5b3a96b8a717f6933ecec892aa7e376d55547e75f7a0577a3a283fb
- bipm:
  - `_negative.yaml` sha256 37cf5ab258130666be94ca74830e68309c8139d3d907320443c94c187babb063
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `committee_document.yaml` sha256 fc91ca27b2ddb0fb23be035c21ee88c22206c8d3fd94fda29ae407eca3273bd9
  - `guide.yaml` sha256 021b4bfdf5de3d2976a647be0cb38d5cda1333e0f3d56d93e25a32d158d3f533
  - `meeting.yaml` sha256 75f4427f109924cf23857b48729f429f60c7f698548ead23fa4fa44a7d043f36
  - `mep.yaml` sha256 3e9ed2f35468fdb2c19c8aeb343e8d6e2474fbd9e724a98f8ae209fa215d72b7
  - `metrologia_article.yaml` sha256 97db3329d6e22c07a85bd2b4b784b9887f2af2679f29cbfdc2c12981db83d8d9
  - `si_brochure.yaml` sha256 cda52c647a94af19d0e741f8d58af0a24542d9ebf0fe2f10c5168a1a2ffc0a1f
- bsi_pfs:
  - `_debt.yaml` sha256 5c02138b3e8ebd31383db66ad9bb9182dd8f18cffb79ddf48abe63da3dbe7145
  - `_negative.yaml` sha256 213d4a21b1a76e7e4782e8f0517992524a1e9faf0912beb3e11b033818748a56
  - `_normalization.yaml` sha256 d3627fb5acd050756180a881afdf24f7afd76ff9f87d47a3cba88361bddc20fe
  - `_status.yaml` sha256 c435aa5cb4ad7c69d9498bcd97ff3ac10a286e118da524672365dbe668c9df57
  - `adopted_european_norm.yaml` sha256 40111452215e431c80a5a670cf85164b2394e62f406d00c40985811e93d5fb21
  - `adopted_international_standard.yaml` sha256 b33a85fc58965ff3aea26578352702535f466cf658e261a3172df0d0cd3f0f53
  - `amendment.yaml` sha256 4cc309cb435f0365ab47481b5b8d74c75957f93cb141480ffaf2eedb03889c80
  - `british_standard.yaml` sha256 f20a506f558dd2eb1c3297cd98310d20a9983ddcf801034fcfaa2b5f5ff304f1
  - `consolidated_identifier.yaml` sha256 692548d3a072902604fcf8cbd62311d22e4ffad731525b585d48391f9e1e3938
  - `draft_document.yaml` sha256 817fa36a1d9e452343a4dca648dd8fab953aa580b5c2a3bd33978be0948a6a68
  - `publicly_available_specification.yaml` sha256 5802d06aaf428e7155c3c07fc670d7554fb8b4bfb23c88db1de2c431583d25cf
  - `published_document.yaml` sha256 1fb117c88162cfd02e017e0f382da7c334779a1582c1688b9f929c5a87ffc15e
  - `standalone_amendment.yaml` sha256 75b2e20af0ee1023b7f071c3ea40856314b6f89ed4e6be9b57aacc3eb9d8cd05
  - `technical_specification.yaml` sha256 de3a98943867d88e80939d57f7fd74efc1443a4c4bcc0b65415b841784f76a3f
- calconnect_pfs:
  - `_negative.yaml` sha256 330c3026827de133eeefc5e48dbac8aab8a6f43ff78656998027049f12f59917
  - `_status.yaml` sha256 42e3ca0e9b8bbea57c9f2688c8afa375949f958eec83f45930bf033dc59aed6e
  - `standard.yaml` sha256 9874a8bcd746cd9479de19028e6931076face8657e20830494f4319725c857ae
- ccsds:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `base.yaml` sha256 d209866cb1a21f6ad408a14017deda6d5c1ca33cf87c3d5b51201d907692ab0f
  - `corrigendum.yaml` sha256 2bd5f86db90ae2565f2e374faa0ec83c5ca1515886c6dc3ab2f4d2c44955f12b
- calconnect:
  - `_negative.yaml` sha256 7e1d16af4035763d528e84689613b9345a2f73f6a7202a49b400a62dd29c62e7
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 8663bd90f031e1ff4f352f28172b6446cd869ee0a625b3b83b2298b7dd130f6f
- cen_cenelec:
  - `_negative.yaml` sha256 73d00c55de056ec4f1e258377e4da030ee42e26e381edbe1b240e7bd61e43e28
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `adopted_european_norm.yaml` sha256 b9d4eee86b99d2d88b031846856777d8e8177ba1e6e6251b62223dc0e02d1d3b
  - `amendment.yaml` sha256 a9a02ceeac22f452e8fd756218495d0b9e6a4242ca70e8d7b1c50aedf607d305
  - `cen_report.yaml` sha256 75e413b74a64133d4de3be16124c1a350180cc9bfb9b743cb942f8aefa02df76
  - `cen_workshop_agreement.yaml` sha256 bd4a271e484a8a6641697feaf24221b76eb564f3af7049d52fd1d0190807779d
  - `consolidated_identifier.yaml` sha256 a7a6a8aaf6fa958a22ec397913dc5ae4993a927500e5ac95e409bc20d1ddca33
  - `corrigendum.yaml` sha256 b3f905dc350a1545521a0e1f886bcc785103c3e699930b682a01bf438d97f8e8
  - `european_norm.yaml` sha256 a243d257ebd86707298bed43f063b724c6acf27f8af10459a02425cc44c6883b
  - `european_prestandard.yaml` sha256 501f75884ee98addc4502d362e5f388adb86e73e37979264901428d655147ef5
  - `european_specification.yaml` sha256 89b4fbb81b65a99945e7bfa1a6ab9d193728e8f5da3b282702f2ded5a63f7aa5
  - `fragment.yaml` sha256 dd623aada6bfa82596c5deb23d197e6c646cf460029afa0964aef91c9c0686f2
  - `guide.yaml` sha256 052c0693fc615056ce90f2e33203b07d2c2ee015dcaf8f7026b5882f9511c8f8
  - `harmonization_document.yaml` sha256 4f66f9010cb4a27a725519354f63ee90098e7aeff9232dfc07f14a1db71a8f11
  - `technical_report.yaml` sha256 40698299fb93de0738e98bb784b4e78e7973508e078bc4cfac4bc32722bccdfc
  - `technical_specification.yaml` sha256 60ae4289b9f9c52478902567d8ffb82d56500041e89d936b5d565180d6f04cb4
- cen_pfs:
  - `_debt.yaml` sha256 61108793b358131f3a06920fc670efd924374ca79009a50f4ebc1cd25460f3b2
  - `_negative.yaml` sha256 5fe48e293a4cef037450173901a3311e47410399bdd9c085fb4d65a01934f7a8
  - `_normalization.yaml` sha256 74afdf060789a0e9598c5f4af25ab4fc90e674903064203debf9b8230c115e82
  - `_status.yaml` sha256 c5cb480cbcb382a1095fa63fa1c189ec34a5a27553551c0b8799215fc5fe3551
  - `adopted_european_norm.yaml` sha256 9bb05e96e74e3d870b574dccb94e10aacd8479537c3af65fefc0ac57639fceb4
  - `amendment.yaml` sha256 e687c9e67ce7918c78f54c7cca83ca2b7f53859526918c644da087200a0c9b90
  - `cen_report.yaml` sha256 0b4ca5f81b4da885069fdbb254c609aeebacc32c3ab8751c5df2a73bf553a5d5
  - `cen_workshop_agreement.yaml` sha256 4e82af55804859ad0e1561e653ee32b9202353c5ff189b7b237477f69a8b8f78
  - `consolidated_identifier.yaml` sha256 f1bcf82138e74d3107301d3bf75d00fff06951270ffb555095bad2fd1b6138fb
  - `corrigendum.yaml` sha256 1856121a34f537a0d9577b81ddd9baeb4f62ffa225e50406df400eb112eb5f19
  - `european_norm.yaml` sha256 1a00e5713d904ffa2a7990f24981ef9b4ec48e5c5f9d61e663f406a556fdd898
  - `european_prestandard.yaml` sha256 a2dcd4adc51dd6f625dff072d02aab6a1cf17ce2cb47d91196c5a41b00ebf22a
  - `european_specification.yaml` sha256 4c7ebd7a33e35adfac82d5872d0e5aabb36c4d59beb2ae7257a263ac842d74d0
  - `fragment.yaml` sha256 3e953dfd3c5b250c779e1b1ce3876c2a5fad348c9e3100b95dc3cc1515533651
  - `guide.yaml` sha256 10e83fd1f46c5783692c8335f3de28362a6cfe7aacf8337d6447a8d8f8e30554
  - `harmonization_document.yaml` sha256 471c2c58f6b8b7b3cc94fc4ce4ed6378579db9d8d251b24b1f8fcca0797d827f
  - `technical_report.yaml` sha256 7424294727b98428b9623087ac4d525a0b920da553162654e8a90c6f4db494c8
  - `technical_specification.yaml` sha256 97a97167180f018476a3690cef3c25a1a500eaa509a9d3a6da1182517435203c
- csa:
  - `_debt.yaml` sha256 76421cc48440b001b044270fb5c1945cab216bea8b6013d8cc1a8dc9e8a4c78e
  - `_negative.yaml` sha256 6a9c33056bab085e9c30bcdc2c84d80bbb1af25c1b34d451e6697069c0b13e6e
  - `_normalization.yaml` sha256 4862af28e79076dc6d903bb06eea02a8f48c773db536ca411b256d4541d8ca2f
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `bundled.yaml` sha256 f0b55a7ac87c78ae9087ee3cddbd385e877059f2d116c2dc03ff94cfe7809ff3
  - `canadian_adopted.yaml` sha256 f91b7d6f2f2d7f334274092fae4788e867e82a6a6c5a445b95ecbdc873e18c49
  - `cec.yaml` sha256 e33867ed9264099080a086e5d3f5b90f0db54f0064f162fbd540f8b5ddc2ede5
  - `combined.yaml` sha256 702deb89f9833eb27d5b50074e22fc3aae64a98ebf64463b20648da72e636e7c
  - `csa_adopted.yaml` sha256 0a38cb9a6fd8f4c3a68060886963ddeee1c29e2254e9a93566b10250573994bb
  - `package.yaml` sha256 0eeccc0a1f128f101fd67a548b7b4a61de030f79d1ed98e7ccc7027782179442
  - `series.yaml` sha256 2f70cc7afdfd547ebb74c0d76e50346b1125f27bfe15acaedc551e0a5af32df2
  - `standard.yaml` sha256 49f1b64c7f17c484888c96951642d1969f45f9828e3422f27b5dfee5d75d024c
- cie:
  - `_normalization.yaml` sha256 eec38d68a860e2c50b56d9f6725a53a37c5d74ba08aeb72e6c7d7e070bfff5b5
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `bundle.yaml` sha256 6aad26a9bd7a4d1d67f4d80ef957922f88b972e5a578323cfee3b914dfaa1e1e
  - `conference.yaml` sha256 65d83aa992011527df704ee91640cd4a7b8bc98ea9576f42be222b3438f2d16c
  - `corrigendum.yaml` sha256 cbe6be9186e0970d68fbe549ecf3d4a5a0857cde021a4593b33d4742c78cc815
  - `dual_published.yaml` sha256 f106e0bc4f8b8e7367a9effb106a771b0ac11d1e281e017b15eb39e96098daac
  - `identical.yaml` sha256 82a36f4e05d98472c57b7391d29b031f0c8f38cdf169f81f816582d5199e406f
  - `joint_published.yaml` sha256 1d11e695c78cb39ac7342619f28cd39f883dc3dd2422a01244c450695b84441f
  - `proceedings.yaml` sha256 283bc37ddceb67b8610a69642d0c88a1c63cd57ba021bb26129a183fe39876f4
  - `standard.yaml` sha256 0768c6a0579078738da1549a5fe5a5acc2da4a99fb6aa2c7eb0792e26e57606b
  - `supplement.yaml` sha256 a7371101beab16421f8bd288a636264f6f93468bd507b63e4105f45e727797ac
  - `tutorial_bundle.yaml` sha256 ebe7103a2f3a6d0592c6210f7e51bf8f4879cdd90027a8985f6eaf28d1195b66
- doi:
  - `_negative.yaml` sha256 0a14710dcc63dfc47200fdd7d7b10bfd2e039a8ec52e748cffc78820adeaa44c
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `resource.yaml` sha256 31d7941c4e1465fde00e1ab92469a9a222bce84a214bf35f59fb9ad766e97878
- easc:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `pmg.yaml` sha256 47cb7a8ca643373f23f783974a2f7dcfe618a84bb58358961b8f6c2f33d2d2da
  - `rmg.yaml` sha256 7c292db89cc73660b2eb93de580eea9526a4de9a330cf7bce3288c6575e11699
- doi_pfs:
  - `_negative.yaml` sha256 f98f16b6e263c3fe7bc0fc5d1ab0b6ab9c57c55ddc80262e2e0e35d895316750
  - `_status.yaml` sha256 ee2181a50b0fb3634c7c7e4eb690c73c2b142d81b49bc124ce508fbddac97ac2
  - `resource.yaml` sha256 78eb6633c2d3ef510e5247bf745f222e50eeb416439ea21a7c38b35ed9d1b80a
- ecma:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `memento.yaml` sha256 a4fbb12f195a199daa7fa6a2860fd0c7b88e80500ee85e75636e5aa5eb1c3a48
  - `standard.yaml` sha256 ce741224d0e0a489edaf93428eaa2868cb22e8ca9ac0c37c06d6800fdf0e1c2c
  - `technical_report.yaml` sha256 23952bcbe3b972f70ac2a11fd04881388ad75d5f6ac606477e12226535f02827
- etsi:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 0c63f2f2163cfeced4502e2efe9af78990b820ba22618a19ae649953f6f389e8
  - `corrigendum.yaml` sha256 bc891e0fa97dfce4d70dbdeff7392d9ab9425034379c4f09f90d8ade24ebaf4a
  - `etsi_standard.yaml` sha256 d36e47a4c7c478d60e1427d43414972c0d7f2e023ed787d75ab76833e7e49fcd
- etsi_pfs:
  - `_status.yaml` sha256 e404f68d9f6b5927f77dda0347fb71d3caa689b33f88e8f9478a11642fb2a271
  - `amendment.yaml` sha256 de60359f0a42c19209cfb21493caa4b5c3844f801c1c34162a4e8fe4462ba5c3
  - `corrigendum.yaml` sha256 5841b6b2c603f36071519beca24bb263a10176dac845f14c6629b891f6beb76d
  - `etsi_standard.yaml` sha256 e04707394301a7b8abc741c7892056414be25a9923ee18b7bb0c94a7c76c4670
- eu:
  - `_negative.yaml` sha256 c206bebcd161ddcc3b3b12045e2898e2e03ebf9317b78a1b61be92540f667d96
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `decision.yaml` sha256 4713bb30136d5d8826b39f51afd9123d908f1fe9ba12e38e74321871a90fdd77
  - `directive.yaml` sha256 23fee66e88cc0e6026edd1cb1a86528ed211ff3e208905468da9430e8be441af
  - `regulation.yaml` sha256 27a0d08420ff7685b54d5d251d4c784f97ddaadb2b80f207558bb08f98a2a7f9
- evs:
  - `_status.yaml` sha256 5ebef97c51fd67ec6371962b5790985ecb651511ee327b410cd1b66d1b4a3a37
  - `estonian_standard.yaml` sha256 5f311c1526af82f2afc2625fb128acd27451c2a28834f66ac6f4e302179b6e0e
  - `international_adoption.yaml` sha256 f9f41ee776614de6a015f00b3467138653d860de26c06abd28ee4afed9aedbf2
  - `national_adoption.yaml` sha256 89c5bf6a9923254208b46ebc3f1b3b5aa3fa7b48590aa0876e8dbfbbb934e9cc
- gb:
  - `_negative.yaml` sha256 183e20b3fbf98cdcf8fabe91887ebd7dba300e0a982cc14d79ccb24b36c95d29
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `all_parts.yaml` sha256 95ea69aebd8d1962b48bfb2b22ccec31fd484913cb37ed1976550501a8fe1e66
  - `standard.yaml` sha256 26bec7ab6cd6eae89a304fe774f2c489d7bdcff372b4050696f1a000f3caeb0e
- gost:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `harmonized.yaml` sha256 cf1d81ce9b6dae9bcaa140849f9c07008d1ec0c721d33cc652284b038cfb0ad2
  - `identical_adoption.yaml` sha256 1e3b57761f0a591d5649c72194875cec71b8a0a5413b48fed27681ad1faa7011
  - `interstate_standard.yaml` sha256 a00d9e9ab2752c7c9ef29a3d0d9a743074ec6881229018bef345abca29194798
  - `national_standard.yaml` sha256 66c68be7d8b0fe9c152e02a3cd64859ccfd596541d0defc28041b00b07e449f4
- iala:
  - `_negative.yaml` sha256 302c7eb6554da7df24d0e019026778ec66e452840e0b1a784380597778022806
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `annex.yaml` sha256 e33e6bf9fc5959d3e2f76b3f24898203bb58ef0a723b9b562f6c80d5b733590f
  - `general_assembly.yaml` sha256 693474f75fca00a874777ba11d624c647bf1435c89573daf7204138940844fa9
  - `guideline.yaml` sha256 a5a109643013fbd3752ef620fb6aedd0c30ac6d8011dfe9de2a39613649c7201
  - `letter.yaml` sha256 3fef63af9ec88d79f0b46cb1f3ef972bf7ab734866bef959c4536425f9d1f004
  - `manual.yaml` sha256 591ef9dca9116c07546473af9f8a11c4dfb30338927e445d683e10209ea15c75
  - `model_course.yaml` sha256 995bb436f4359a67dbafc49ca10aa18e924e570d48a464f13bcb9ef52c478714
  - `product_specification.yaml` sha256 3996196fd10ee53c0cbb221ebb81ac9a70ae0ba8263ec7eb5f9b02f04740b002
  - `publication.yaml` sha256 125cffb404acc8dd2cd297e52990f2ae88df9d7b320149561a5f57a74356b4f6
  - `recommendation.yaml` sha256 80832a5b8ce9a5cf6a2f6a66270e24bb1dfd246917622e700faa0b2584fb7639
  - `standard.yaml` sha256 a1016508d71b92cf698ab32a234586ffe147635052d7bd38059ec0f7a816637a
- iana:
  - `_negative.yaml` sha256 d0f6e1bc8d7e6e674e360fe6e9132c015d1c3bf69605a7ae052f0888443db595
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `registry.yaml` sha256 2077673fe12fb728fc31ede8ff56117265cdcea5d35925aa6470a3fe07d56251
- ieee:
  - `_debt.yaml` sha256 997a599c0843a7630743fbe93722ccacb7891c9d85a0965aa25bbdab86d0665b
  - `_negative.yaml` sha256 fafff0df03c9bc6ebf66ec624d5cc8356282f37840bf8b85ba252e1a5ac6ad6b
  - `_normalization.yaml` sha256 7ec4e550d12fd109cd63b9a322c56824ceacdbc7c85f77e1abdaa2e4c112e2b2
  - `_status.yaml` sha256 9cf15a660741d3c03421a990c4119cf0ed257effcc9e4b862cbc34a5de3dba1b
  - `adopted_standard.yaml` sha256 fdb0a97dade196cce9022ab04e5de9ed621e8062b3569673559c4b60695740d3
  - `aiee.yaml` sha256 850ececc25ce18e1584705e12e778660b7227a6eba511523f0bdf83cfe75b320
  - `amendment.yaml` sha256 a4069046d19ad39206044f68a510322236b06c55373e946e2e416e1ad573c98c
  - `conformance_identifier.yaml` sha256 b8b2a201b8c71cbdb8137f76292fd476bb191bebe661ed44349b11f5b5be222e
  - `corrigendum.yaml` sha256 a4fd3206e01e65a308080ab5e9320fd9b7bd14531488414cd04754b38670c8d4
  - `csa_dual_published.yaml` sha256 639707eb717e2b179d01899b8dc771f70c1e7668d0a45e6a009f5933160e456f
  - `dual_published.yaml` sha256 202aa85abce13db6e9cdaca08a03d1230c35d55794440abab4c7e4a247e24591
  - `iec_ieee_copublished.yaml` sha256 05aa9a3685d3c93410fcebf01c2e18eeddee564814dda6ad101a4daae43f3d71
  - `interpretation_identifier.yaml` sha256 798806ea52497499eba619889c7cb45f7392bb187419020cc2cfdb1ae255d4d8
  - `ire.yaml` sha256 5b214f2ca0fe688fa24e8199946dbd176bfb8556575bc08fbf40fd138a5ac287
  - `joint_development.yaml` sha256 c3caa2bea47e1eb10a583aaf51ca805c3562a3900e199cd499a4ee237d294579
  - `multi_numbered_identifier.yaml` sha256 eed3168c4c7dc4ef2ac99c6769428550603329370d2329c0085f1cd24e4ab78d
  - `nesc_edition.yaml` sha256 dc1720b0d5d5c4043322a7a5ef81e959190c9ec95df8b0cea3f13d00149c63d0
  - `nesc_handbook.yaml` sha256 449bd500fe4583c3673e5448f03f3fe00f7a89da765a157c316677c0484dfc06
  - `nesc_preprint.yaml` sha256 08480e6b299af58961ed1a87fa7ba153f71959f47004738c26dbef67955806f8
  - `nesc_redline.yaml` sha256 34da306bdc68ced053cc691d6b7fb01c451116100edcc71707331970944fa7a3
  - `nesc_standard.yaml` sha256 f23997e5eb0ffd6a1d26d1450ed43775306c007af149c912989b5a5f92d2b10d
  - `project_draft_identifier.yaml` sha256 f883a72c83d0cf49b8d3b8b3ecb2d33024cf35319988d86350d9916f3ed9ae03
  - `si_standard.yaml` sha256 cacab39589cc509ab67d7c087f095f9b170f69992dba79ac7445ea5c60a4e3a8
  - `standard.yaml` sha256 a518f95a0575539010a4f71fe9119c68a6f8f2f9c1b10d5a3a7ecaded41cc051
- ietf:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `bcp.yaml` sha256 5550f54365fa3abe45c266d956fc5c0bc239fb1e652ca3abc845ea1d8d5bf764
  - `fyi.yaml` sha256 8ec558a40b6462fb419fb5049e5d8217452058611312f6ca14a88f566dc6051a
  - `internet_draft.yaml` sha256 096c4e2216faf1f9983947a7602e74abc9e7e0c8c3eb648a1b521da621976138
  - `rfc.yaml` sha256 052b2b9cd92ed30cebce97bb855092ae47c74c8240c712456434d694c3130260
  - `std.yaml` sha256 3a320f9cb2fdacb6bdc169971c2bb4300db7c0a986592886e5f2ceda0125ba01
- iho:
  - `_negative.yaml` sha256 581a225fc48f7f2058252894908c7221d3c0cf5eaea8ce1850002e5bf249bd61
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `bathymetric.yaml` sha256 731ef7b1d93899b611dd16c7d5cc6d604c402f82ffa6c9a8a76a2731e2887051
  - `capacity_building.yaml` sha256 f62d222ed6c81318939be761eae23f016d698af52e4fed7db827b9bfe9d2cfee
  - `miscellaneous.yaml` sha256 70083ab4527a143a2576c66dba18455b4058b6fcc962f561479b41f660067f14
  - `publication.yaml` sha256 e2bf0f978e20c68e8a1d3d881b969c0f34b58864c303bc59475808ccd101d5b5
  - `standard.yaml` sha256 946767690892542b96854cb4491a497d1146bebff1e82440a448af13131e8575
- iso:
  - `_debt.yaml` sha256 2d0d74f8ef7e66a4362ef04056479234ef9cc0959ce3925fa054c921bece3474
  - `_negative.yaml` sha256 dc6c35d0837383783077cc50039465730b14d0682e7cd4df9d337e99669b7c72
  - `_normalization.yaml` sha256 84b576557bf6b86345e551fc312ad1fb6be5de90c5bdc4cf914dbd71e196c9f0
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 bcaab3b1240659238dcddf9690fb79e25f5a59cc87d42fda31dc19f535ebf885
  - `bundled_identifier.yaml` sha256 09fa75b36625491a4d64222cc5cb34fa10b250245c6d0acd86695e67b28779a1
  - `consolidated_identifier.yaml` sha256 fd9738b89bb721576c6265058babd6be617c4bf2108c02569f4548f0f40dcc69
  - `corrigendum.yaml` sha256 d2375bad18b081e0f530b73b42cd2c21e09b2d8eb03cfdbe11d81b217a4e70f5
  - `data.yaml` sha256 35be461d53197750206c91703af499ed2a57858e1a537f1486af6d532ab0c4c1
  - `directives.yaml` sha256 0305cf291deb4f63ed993ad258ebfb953de5f72526c23112ecb777c5b2fd8ea2
  - `directives_supplement.yaml` sha256 a4b8e71c008f133692dac4b63ade53c741e706fbe80ca10d46553c4ccebaf216
  - `guide.yaml` sha256 a8193a3ec78e5ee815f1d7497d7304b59bed6d0975d77c746517461279ed8d7e
  - `international_standard.yaml` sha256 837473cf6861b0085de5a560c5ad0759ee4759a27553051685539941a3d65c67
  - `international_standardized_profile.yaml` sha256 94c76f016f5a6b2194cc7ad6ec18b2e2d59bdedc5e959af4625b03b047ca6ddc
  - `international_workshop_agreement.yaml` sha256 ff658d9bbfb307199ecdd9c3194e5da7e365b02f9047e39d5eb8aa95d290828f
  - `pas.yaml` sha256 8ec294bba89c143755a45588454950620e05ad08988fe9981763dc5280245642
  - `recommendation.yaml` sha256 7af94512455bead7419aa43bb468b2fc13496cf3a716e502e26a0d09df7cf3f4
  - `supplement.yaml` sha256 a113e948609062b536268e1d23e1a78d6ff30c7404f441c80fad67c1909b0039
  - `tc_document.yaml` sha256 829151516091f778b9602e42f7e739a3bc2bb84f481b6d5c77115e4eb6f3fee7
  - `technical_report.yaml` sha256 817c261c6a23e5237fc8ba7f8b5064e3ac23f331b8a4a4106191b6e7acc1b553
  - `technical_specification.yaml` sha256 6c5f4ea248aea7f2f54ae5fe5488ab663cc19cd9f81eb0b4a581236b8e21b75e
  - `technology_trends_assessments.yaml` sha256 feaf1888cdfe02d4917695fffbebb59bc9772b57280046a81aaf0344670fece1
- itu:
  - `_normalization.yaml` sha256 144c78d636cb4406ba9d0f0bfcf5f7b4052ee4a3fbebc42ee37fb4b18a0cba23
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `addendum.yaml` sha256 1fcd151f88405bb607469bcc71d715919eb174d43e83cc937af88c9995f41c88
  - `amendment.yaml` sha256 d66b975a5ceb413031693cc088b67688ebff1bc3bb6c077dec60b0214afd09d0
  - `annex.yaml` sha256 6dad1840df07854fda43c325cabf7540db761890022a62c676b375df32dd94c7
  - `annex_of_recommendation.yaml` sha256 818a298a304d07fb723bb4de0ebb11d5975feb9ce7a77f14fb785e4deeb0a314
  - `appendix_of_recommendation.yaml` sha256 4b46771afb6e7b28d6b8998e5eaa8f9d9d2ab6b9a1fabc86bf28bd9cd3ba1836
  - `combined_identifier.yaml` sha256 0c14fc398d337eec51cbf35b5a0906e499940e923e62d6dca4e92a443e50c91d
  - `corrigendum.yaml` sha256 da4f4d4e901d1be8983d1f07d04afe7e4c36436b09203216f28443ee6d3819c7
  - `errata.yaml` sha256 a28fede61f90df834491c37040c028e3c8a770f5ffda311ccdf7fcd271e23adb
  - `handbook.yaml` sha256 4ef6a7f27902ccc901a11239974e5ae6de427eb81e8127055a394ba3ec7dbddd
  - `question.yaml` sha256 5184c3defa5278fad8010be32feb2cb1cb35a101d9dbe875b4006c671ae8ef9e
  - `radio_regulations.yaml` sha256 9c5e2d66ebdbccc9265f920513ca8b0853c17f1c5af50a1ff4e44bafcd40234c
  - `recommendation.yaml` sha256 ab3a999ad7a27d776a87d373df8ae0cc620b91eb9713b3c56f8c154692251c32
  - `report.yaml` sha256 030c558c66d73c6b2f88cfcb285f80ca7ded377e7120dd55394d0661f1c8bbf4
  - `resolution.yaml` sha256 e467aaee64bba5c13a6eba62fbcf742d5756fae25e8e2f3cef43fa3f85b676d5
  - `special_publication.yaml` sha256 2061d1e8a9cb8b83af59db7d9bd9750fe51b4354c9c3a5321f10503551fbcc3e
  - `supplement.yaml` sha256 0313a37012d9e0b7036eac1148cb733faeb35a6ac4d828b7901d4c39a37cd045
- ire:
  - `ire.yaml` sha256 5b214f2ca0fe688fa24e8199946dbd176bfb8556575bc08fbf40fd138a5ac287
- isbn:
  - `_negative.yaml` sha256 9373315c983fd1b9b9dac2a39112c79bc98192086d7c0bb6f4e4d1c706f4fe89
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `book.yaml` sha256 6fad7222912f582f7a099382d969debf6e9f368946d27663a61be502422e5e84
- jcgm:
  - `_normalization.yaml` sha256 10d8816c6612a4c29da7735fc9f4b1cec6134ccd66b8ff6dd3abb5ca21efeaa5
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 9df5c7bc61425cac44dfcc2960879815eae9a8dcb98bc5c5f8bedad73102bb27
  - `corrigendum.yaml` sha256 6a6fb916d8325e9dd0dd5a8e76f9ce89e25d4d0b84bb3338f7c59a27824ac548
  - `guide.yaml` sha256 3e1d5a6d108f6e7ae2dcd0adc061fcd91c3224975b7ef4930ce83f5bfb800b03
  - `gum_guide.yaml` sha256 b6a69daf3c7bcd878b55597aa3d043217bf72c04d17085e384773174d2b3f389
  - `meeting.yaml` sha256 c6e20922bd81fe49dfcbd6ccef9760164cf6b7f4260086aaed1865c245912a8d
- idf:
  - `_debt.yaml` sha256 a118ff5b05502b712a2a9636e0412f427a5ab585cb7e66417152e38dd1c4a246
  - `_negative.yaml` sha256 fec98300dae73cdde1b585ca0a1bab8d73e23be3cff406414cd0e0ec37d5678a
  - `_normalization.yaml` sha256 3d8f394af75c510a11b63075f2366c8f25aa58a29aae2dad314fdf3e7c5e9630
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `all_parts.yaml` sha256 4f9686f6b46b79b875d8e894e85c1d2fcd8ee6b864fef2cd01ab5a1f615fde1c
  - `amendment.yaml` sha256 4b694c3e39a3b90afe195cb1205d66c77f11bcf3d4514d4bc3108a46daaa83cb
  - `corrigendum.yaml` sha256 216aa92f0e8ce94100e3b6808fbac75560e872804b5003211d88d9eba125387f
  - `international_standard.yaml` sha256 0de0ac543a64742856c5d4a44357e30709f780dec3946bbbfd8d696bde86e4c3
  - `reviewed_method.yaml` sha256 93c40c4fc0e6fdf6358fffe1a7ea0b914825b6b127ed3d43a31d6cd93bb6622c
- jis:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 298dd02bf2fced7a25b498198e22833d10348bfde126ba20c6f385d9a23eb7d9
  - `japanese_industrial_standard.yaml` sha256 fe34dc03ed5d63e820710a8b54d86c99d80add1bc06466a95fe035000cc22354
  - `welding_engineering_standard.yaml` sha256 fb30d3e9201e04e12eec60727188b003cdfd6a8d00d8cfbb33527afc8473f439
  - `welding_engineering_technical_report.yaml` sha256 0ec0ae5400a66658821905e5402d15eb8ed1b41519dcdbea1d939b4889ee6699
  - `welding_engineering_technical_specification.yaml` sha256 b052559bca87779213b98e1ec46396cff8774f7d92b7e2386862226a083a927c
- nema:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 73887c2c0559ad478beb7aa4078e72ef7269265ffe35409121479ef8a1a79b2c
- nesc:
  - `nesc_edition.yaml` sha256 c19fd9149de109173f5b251a5d03073f16ef47670e92701573400e68b3be7bb9
  - `nesc_handbook.yaml` sha256 deb02c1c5008f6fbcf8ebb098c5454ce476c77d095fdf57a7955192614a13f55
  - `nesc_preprint.yaml` sha256 a750adec73ae3b9259161727e7cdb600538512826d93076b4891f2c7a28267a1
  - `nesc_redline.yaml` sha256 34da306bdc68ced053cc691d6b7fb01c451116100edcc71707331970944fa7a3
  - `nesc_standard.yaml` sha256 f23997e5eb0ffd6a1d26d1450ed43775306c007af149c912989b5a5f92d2b10d
- nist:
  - `_normalization.yaml` sha256 0b88c19e08124985e1864d3ff2e498485cac9cc5cd8272b554eb7351ae7a7e3b
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `circular.yaml` sha256 fb2e72a3ce490f8aab0e20068d51a81ba86bd6c270c871f8eda073754841e5b7
  - `commercial_standard.yaml` sha256 6a9db4f5376be60de7594e80a363fb7bd66ab243004c09d4554b79b48950c0b5
  - `commercial_standard_emergency.yaml` sha256 c2a868401ee47c38208e240cc27b7774116db335aeebed5477a21a7a9d8f865e
  - `commercial_standards_monthly.yaml` sha256 c719ceeac51dca947ad1534793c389d698bc467c00ebb1cd3a556eaf82f7220a
  - `crpl_report.yaml` sha256 1efb513903ebba3cfb9f0d828654c2b941f2685c7a20c27c57a24e17f6db0eb5
  - `federal_information_processing_standards.yaml` sha256 e875fdb4efc3057d922195cad18febe3e13651191532b2cb7904e2b12fffc5d8
  - `grant_contractor_report.yaml` sha256 2bfb81d13bef7919db6949d3d1f35be4d65ae2ae43884b6281e1e21e76450018
  - `handbook.yaml` sha256 12134380675912627a318fdfd35826230cfe029c239c608be2459f41cf4b96a8
  - `identifier.yaml` sha256 bfa4657df71770410d12cbcb9dc5eed0c6751dc5b093c2a67aa0fdb5640059cd
  - `interagency_report.yaml` sha256 b5717e54f8cb32b9754ae4a346e5e0bc08c4680474db01a0135515039f623d62
  - `letter_circular.yaml` sha256 cddb43dbe288ada510a49047fc2b05b67c060620270ec3cc3c316e92fb2a406f
  - `miscellaneous_publication.yaml` sha256 ecdf03649453ad5c103a95de48591ec4f27784529803a5103f503e0d53ec8566
  - `monograph.yaml` sha256 fbea7216b2591d4c0c9a6aee0e5a545d277961921f862050d9e40a5cfb2c4f6b
  - `ncstar.yaml` sha256 2a0b2c547c4518059990401b9e5287cff6711d7c744690185387ab9db4a76681
  - `nsrds.yaml` sha256 61b679de4bdbf5224204341cf8ba6e9ad33b928497570eff3bc4e806b5e12564
  - `owmwp.yaml` sha256 6cbf12dc66600bb86354f9e4707eb860d6c50d471dc703f32da8ef3c12e1f30e
  - `report.yaml` sha256 0092567449a30f99e344067731f45a9c2593c868a4e9486a007cd072142c360d
  - `special_publication.yaml` sha256 975973440ae5cedf3f0c6762e41b6cb12cf341b363cc8732ba7982f6d42d7e8e
  - `technical_note.yaml` sha256 5309cbda15ee3a23a60c4a1471f489daefca61eb87aa9258d87b32a8a4aa46f8
- oasis:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 703f0030c651c16f698c19771e8871903a71292518c2c516ea4d63c769729920
- ogc:
  - `_negative.yaml` sha256 93443b8089887f56af615bf5f44f7f43805c2b0da5433b2e8d18380e22d67815
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `document.yaml` sha256 ed599cc8b90aa9dff82787271aea54b2516c90331cc6f8d125a21a96f4ca7cd3
- omg:
  - `_negative.yaml` sha256 d00c8f683b0ddb83f4eb8888fc8fb5af4cb733bb80afa52677e9ef97a832a53f
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `specification.yaml` sha256 737519fbe621d61799f1a4334fb5320f80b627a7ad10c02a5f0e9bd64ecfed4a
- oiml:
  - `_negative.yaml` sha256 47e32a642420f1e450fdd274cb3deec976a2b1f1e92324cda95505bf916702b9
  - `_normalization.yaml` sha256 a377f9a4ff56d03c0d78ffb2f128359ec82cc03004a1399cbb134cccafaaaed7
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 96d91b77cdb47616040a80a6804d9c7b0836d8aded330a36fcb5052c7a042551
  - `annex.yaml` sha256 af2bf657db13a727359b6aa976cee9189ed919e43cc34ebfe7f1e629a25e8006
  - `basic_publication.yaml` sha256 b3e9fe9456f5e81b3779ef97a567fa68d89b3a5ac8b17cb6689e7aefe1462855
  - `certification_system.yaml` sha256 177e3d4e9769cc6c5b274c21ecf9945696a8cb0b4b6ab79ca3e7ce038d47e282
  - `document.yaml` sha256 5f8447a0b96640e1e7c93c1011f2a0b31cef561181c05307a562b1f06c767a9c
  - `dual_published.yaml` sha256 70e6dc87f78bb2d4e0b6ebbcfd49a0bca5a31257211fd847c9025d23a0e61124
  - `expert_report.yaml` sha256 112b810e855dcc138247d63d386f1276b729e6e741ffacd32cf0fea90d45fb34
  - `guide.yaml` sha256 3b06291fdddacc6a3fcfa0f362647d4d14aa91b4e1870aa4acd6c228d9bb4daa
  - `recommendation.yaml` sha256 d1205a7b1b67a3b536fe255c1a2975c9225285dfea729c610bd88eee7cf44091
  - `seminar_report.yaml` sha256 35781ce9779d1aa7e28b40f62d799d7e8dfe50c344fd9d01c768d5a71556275d
  - `vocabulary.yaml` sha256 1961e5ed665eb2c6a05337e462bf887a74b9d4c6e5ecc48291c4b0bb532ae63e
- plateau:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `handbook.yaml` sha256 f66c0dc26a14b56ef0bdff6313bf9d8121ad69527b8986935aef5d5d4ddc4d75
  - `technical_report.yaml` sha256 cb4bab1b5862b65a2754742a24b7e7f9abef233953d3779db30cef98b2249f6e
- sae:
  - `_negative.yaml` sha256 749860e3def590242e3fa7a0599dbabc2ebb02ac0d68d096cd471feba4175851
  - `_normalization.yaml` sha256 bc6eaf8eccda72db93ab240620132e2ca34e314e1f83b88749a98b312f030aa0
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `identifier.yaml` sha256 b86dadc8211510f215c7e6882c61b0126b2d1b7fcecefb64c4f00ea878669628
- tgpp:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `technical_report.yaml` sha256 f72e6ef29d06cdec8ec8e99483ad88ffdfd6554fbf8cdd85cd54f2537e56da39
  - `technical_specification.yaml` sha256 2114751c95d0be80d0032688e68bbd089a08963f85662eff868d9d54859cb7ad
- un:
  - `_negative.yaml` sha256 cdc4f70c96b63573f51c24431364cffa981b46b846926f7197aac2e2d7c99c8f
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `document.yaml` sha256 c0169b7969e3fc58b3bc76f4966efb97e3f784d8e0b8726cbb4222e85dfe8a6c
- w3c:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `candidate_recommendation.yaml` sha256 170cfca8456f117b438f608c9d6e3f98a3004d51d5b55fff1d7935a41e8a68d5
  - `candidate_recommendation_draft.yaml` sha256 fefcecf7b144eb7c80ccfd4666b94148ff526c95117824f8eb95858d2822e9fe
  - `draft_note.yaml` sha256 d94fccc6255984c7f6df6c69e2740123f6a502d111c02186dbf941c513917013
  - `note.yaml` sha256 6fee88c73048cd80cc5ca71022994daad17e1e8d0b81cd30969df12e6ccb91a0
  - `obsolete_recommendation.yaml` sha256 6a0da68507f6dc90c53a5389ac58e9b904610d9dfffa9c4370e1f48d36550bb3
  - `proposed_edited_recommendation.yaml` sha256 7319c3210fcd813ed4f6fe50a11c4dde22806d463fe7f2e73ce3be7c45868272
  - `proposed_recommendation.yaml` sha256 a830895831e1858e2fbf20df4cd1f5322aafbeb5e3e7a577014a9c45c4f1860e
  - `recommendation.yaml` sha256 3aae6a5afed66831bb1ce678652d06947f0a44b64f3adfdd51127064f6860c1a
  - `standard.yaml` sha256 b54aa01bd8c2e1291bcae919aa2f1b6fe22d4088bbd135d71cae0badb153938d
  - `superseded_recommendation.yaml` sha256 44408531c260655b5464e30eaeea70de4e12ec5fc6f943511b1bd0def2643378
  - `working_draft.yaml` sha256 3ca41c77bf58b69916c62c3e54bc6bc2175e5081faf5fe376f96ec508f531dca
- wmo:
  - `_negative.yaml` sha256 36f7e8c75c60fee09c32c1abd2295aaed3af5014d6d1366cb480d89a772ed673
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `annex.yaml` sha256 e591599cfc83d8ae5cc52f51bd3818dc45bb7e7261645012b511cb88f70c0839
  - `publication.yaml` sha256 dbdc03c1007ce93e0ed95089b640e07f818928459c9d0b6456c8d2e6f1925124
  - `standard.yaml` sha256 95d2a85f1b27a06926d8fcd95b49407bac4bb0be4af0c8f964a3d711e10b3362
- xsf:
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `xep.yaml` sha256 98714413184a63862f42e1640302654f7af65be9df4a43519e60fb9d37b11ca8
- aami:
  - `_negative.yaml` sha256 633b377af82c1cfef62272d822a8311d99ac10b60fb8d94a888626eac9de1ec3
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 a03421adfe4ba072c09e32c583f06d8353832f9e365d0608813576aaae5c3f2c
- ul:
  - `_negative.yaml` sha256 b840e4be6cdd50bb580cc25221081c0a40905159b0814f0898927bf89841bd10
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 0e197478b1265dbb675a8527c15907bade5c9573775fe55c68bf2a90785becaa
