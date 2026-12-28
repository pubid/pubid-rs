# Vendored fixture provenance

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
a byte copy of `tests/iso/` at the previous pin. The `ieee` slice is
the port that followed: a byte copy of `tests/ieee/` (25 files) — its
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
gated rows and the 49 negatives gate.
The `asme` slice is the port that followed: a byte copy of `tests/asme/`
(3 files — the single `standard.yaml` class fixture, `_status.yaml`, plus
the exporter's `_normalization.yaml` metadata) at the same ref — its
`_status.yaml` is clean (0 known mismatches) and it carries no
`_negative.yaml`, so all 961 gated rows count. The `_normalization.yaml`
records the spelling normalizations the corpus re-export attests (the
space-separated `ASME PTC n` → `ASME PTCn` joins, the `ASME V V n` →
`ASME V&Vn` fold, the `(SPANISH)-year` → `year (SPANISH)` reorder, the
`Proposed revision of` → `Revision of` fold and the `…/ASME …` →
`… /ASME …` space; exporter metadata, not corpus rows).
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
(4 files — the single `identifier.yaml` class fixture (15 rows),
`_negative.yaml` (3 rows), `_status.yaml`, plus the exporter's
`_normalization.yaml` metadata) at the same ref — its `_status.yaml` is
clean (0 known mismatches), so all 15 gated rows and the 3 negatives
gate. The `_normalization.yaml` records the four spelling normalizations
the corpus attests (`SAE J 3016` → `SAE J3016`, the hyphen-free DOI
spellings `SAE AMSQQA250/4B` → `SAE AMS-QQ-A-250/4B`, `SAE EIA649_1A` →
`SAE EIA-649-1A`, `SAE AMSSTD595` → `SAE AMS-STD-595`; exporter metadata,
not corpus rows).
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
all 200 gated rows and the 9 negatives gate. Every row's hash, human and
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
`_negative.yaml` (49 rows), `_status.yaml`, plus the exporter's `_debt.yaml`
/ `_normalization.yaml` metadata vendored for the drift gate only) at the
same ref — its `_status.yaml` is clean (`clean: true`, 0 known mismatches),
so all 871 gated rows and the 49 negatives gate. 870 of the 871 rows are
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
  - `_normalization.yaml` sha256 4f6b125d396169683f6908b7cc037cbcad2183b022db6e193716b5e5d47727fd
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `standard.yaml` sha256 437a1cff77a9f3451f92be43f4e5992f8eedcdae4773ca3360522b87854e1b82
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
  - `_debt.yaml` sha256 ef5cc07b74fc45dd88083e321e9bbc48816fc7b5b9b2446b418c65af0169d83f
  - `_negative.yaml` sha256 b268992e8a46bf0926056b85b56aed6a8b3a100c25779e264eec419b17b13604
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
  - `_debt.yaml` sha256 baa4d2eeac92b8da7637ad6c957075c0b648bd18361a01728852995487f67a25
  - `_negative.yaml` sha256 63a7423416e7e4e29d8f901cd9015647da7eebf776dc59e4ff87e16760201620
  - `_normalization.yaml` sha256 d3627fb5acd050756180a881afdf24f7afd76ff9f87d47a3cba88361bddc20fe
  - `_status.yaml` sha256 c435aa5cb4ad7c69d9498bcd97ff3ac10a286e118da524672365dbe668c9df57
  - `adopted_european_norm.yaml` sha256 6b4247704e5aeae054f21259a1a81fffd895988720650a7c1a83eb9731d85823
  - `adopted_international_standard.yaml` sha256 9668f951052bb8878482e7076a5ca857684a61368d79bd8d5ebb63f82f7e5150
  - `amendment.yaml` sha256 2a8770b5aa76e704a98c0427e935844b5a9a2139e3305352077d5b03fa8eb480
  - `british_standard.yaml` sha256 f20a506f558dd2eb1c3297cd98310d20a9983ddcf801034fcfaa2b5f5ff304f1
  - `consolidated_identifier.yaml` sha256 ddfee31946be6ec478e0fdb2addd0595597fcce43c3890ec3afd98e69085c650
  - `draft_document.yaml` sha256 44680ee588be488c8f9e1169779ae0b0b7da066b56c22a4f8a80befee251f49d
  - `publicly_available_specification.yaml` sha256 c1a14bde2e0dcd45680b121e296f9c29b6ca7ebc3b43e3aaa21b1e8acf82adf2
  - `published_document.yaml` sha256 501eb32bfd7f3b05f40a8a971ff489fad56656ea42c11448b779aada9d122cec
  - `standalone_amendment.yaml` sha256 75b2e20af0ee1023b7f071c3ea40856314b6f89ed4e6be9b57aacc3eb9d8cd05
  - `technical_specification.yaml` sha256 dc9f4b339e96917c8be5d512ccff2fb62950d600b0a75aa22e59fba560c990b4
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
  - `adopted_european_norm.yaml` sha256 3ac6a85771ed65e2b2afa9ea3f6001e4edf5d57757ca3e5f4089062f5e203929
  - `amendment.yaml` sha256 69960dbd85d328a28ab013c7437babfe26a1c6d87ac305a6b067fbced14760a8
  - `cen_report.yaml` sha256 06f4028021726101aa672bceb5203382b7628ef0ea1876159093088017cace95
  - `cen_workshop_agreement.yaml` sha256 ea9cb8a9e5cbdfc0541dfdf89b6f7eb9e798c8f9a3f491db6840e645169324f0
  - `consolidated_identifier.yaml` sha256 959fe6d824f25d413d4d0f92d00785348b372bc185a574b6877f921ff21171f4
  - `corrigendum.yaml` sha256 a5ef68c97c98a299c092e894fc503284c945386470371f7d8846697a3d08d890
  - `european_norm.yaml` sha256 62d9bb8bb5fb0a4db19995c4ffecdc14daed2b1c439e1a7d9ecb1811c8cf3f7b
  - `european_prestandard.yaml` sha256 196773ce4a00172c8f4a96edd15119704a55ba034e5e340b33b62512310d333a
  - `european_specification.yaml` sha256 08b57fe33ba469d3de5692dcab51795b61c6273a04a3bc4f1c1bb4901f978696
  - `fragment.yaml` sha256 9956dcc5a43f54bd84a0742a85e0d65549ac2f453ee89d75043f594942ea8af3
  - `guide.yaml` sha256 c33884dc028dc4f63098b948a7e6a3e32704d1ea00c1276383e20de2956ae01f
  - `harmonization_document.yaml` sha256 c1a5a88bfc609b6625a560a9b51911e5afd4664b91ba7962404801ddc726aaf6
  - `technical_report.yaml` sha256 d7f73dea933acf66c1c7b9db46f04c8b6b7746de14e918e004716da2f9ac2b5e
  - `technical_specification.yaml` sha256 030b024c5a18c4a69e58da473189c74eb576dc4858272c24bcf168995b0dd1c7
- cen_pfs:
  - `_debt.yaml` sha256 3ea2870267bb4373e2d4b0f8a6524886a74c84f3c4787d7f0345de31b0258c08
  - `_negative.yaml` sha256 5fe48e293a4cef037450173901a3311e47410399bdd9c085fb4d65a01934f7a8
  - `_normalization.yaml` sha256 59e2961a79dcbb6db2502965518ee888ab475fbd6fc41afdb00d61680d53447a
  - `_status.yaml` sha256 c5cb480cbcb382a1095fa63fa1c189ec34a5a27553551c0b8799215fc5fe3551
  - `adopted_european_norm.yaml` sha256 2cd7a09404bd4bf703b15a74f65a2b405a00cbeea29989c72955295180854959
  - `amendment.yaml` sha256 12558585618ef890f429f160f1a6424a7909e572092f671fe88c1158fa1b5993
  - `cen_report.yaml` sha256 0e401f2efe3d75f9103c3fc1b2a28728d79619df575eab362ffd697b57f11e94
  - `cen_workshop_agreement.yaml` sha256 d1eded374a7af55d42688423f9ed5f7c3d88d59d5bd1ebb9390a097d8ec1716a
  - `consolidated_identifier.yaml` sha256 f58c243cb89d0536e12abcfc0aea84a44c3e3d8df12f3ed3538436b531f3a95d
  - `corrigendum.yaml` sha256 27ed5914291e6dbf525124800711291787dd5193e55314f9abbe72e6e2161d17
  - `european_norm.yaml` sha256 74d715a22cd1868c64e4bf916e2e26d98007a5b552933cc930656e49c27723b4
  - `european_prestandard.yaml` sha256 8ee222dccdbcf28202cb21e7bc2cb302cad6d6121c319222de04034b3a1f41c1
  - `european_specification.yaml` sha256 ce0c7bc462e98073da8fa510a82964eed6975bf2aa8455ddef73bd81d91141b2
  - `fragment.yaml` sha256 74c0a8a53ae9c91cefe72e70b23b483dd2bf736d24b72cf5734d7038d75f7f65
  - `guide.yaml` sha256 5daad3361eb8cbb82744aadef6c119e5c0d85ffdef22701586c8fa99b8b47354
  - `harmonization_document.yaml` sha256 8c3f9cf0bd321ca212a17998dbe806a78600e5f8196b3863132caab872ac419e
  - `technical_report.yaml` sha256 36693be5b69c7d53615725ace82fc56c4ef48aa5601ee09fb19e3b95cffc0a81
  - `technical_specification.yaml` sha256 22fda5d58d3c6dc7b25469955fe71048a9ec78d16f43646edcba7336d358a5ee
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
  - `_normalization.yaml` sha256 db375d9d2cd74092500188f85c62698984f0bc6e49533a8065136a80d0a60fce
  - `_status.yaml` sha256 9cf15a660741d3c03421a990c4119cf0ed257effcc9e4b862cbc34a5de3dba1b
  - `adopted_standard.yaml` sha256 84f97ec55f7f70c05d9ca846af337696d615724bef06ff2088c6497b60aa9160
  - `aiee.yaml` sha256 850ececc25ce18e1584705e12e778660b7227a6eba511523f0bdf83cfe75b320
  - `amendment.yaml` sha256 a4069046d19ad39206044f68a510322236b06c55373e946e2e416e1ad573c98c
  - `conformance_identifier.yaml` sha256 b8b2a201b8c71cbdb8137f76292fd476bb191bebe661ed44349b11f5b5be222e
  - `corrigendum.yaml` sha256 50e7b403feca8ed539a4c9305f658b0b4d6964ed730fa88d8efdc6ee3410d824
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
  - `project_draft_identifier.yaml` sha256 ccf16aa549dab750a9a3f551ff425c950e5183f90b05463aefcafc8736027073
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
  - `_normalization.yaml` sha256 491d8d3949c93fe137b1c485f7b44f1d8dff917a6f18e6e840533989a4aaac67
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `amendment.yaml` sha256 b26ea9fa40e9bd7d189e722000b8faab2de64c367b080b0dd8ddc378b7255405
  - `bundled_identifier.yaml` sha256 b65350c2d79792c9c388dacc61a856964c198882a5948fc60c2983d7ddd9269e
  - `corrigendum.yaml` sha256 baae37907f9ff05b327035235cba87c4ec8acee6e14130b8d57e3a7b2b7f56df
  - `data.yaml` sha256 d88cbf9cf9b596cedcef79ad27bfd1ea2a5cb0f0bcf30a3e3a2fe35022b83230
  - `directives.yaml` sha256 4ea337ec3f4f058cabac98c2341707689f1c306280b0a36606dceea9b2295eba
  - `directives_supplement.yaml` sha256 790d310cd73dcdf19f5039d03c3b9af2590d115aca8ecf8f378ffdcc2fe2b91d
  - `guide.yaml` sha256 ca02444de7e6dc6a6ad816eeaee172a87449f61ef3101f4bed246694d8b5c9f8
  - `international_standard.yaml` sha256 8fbb7cd6e597769b844c825f54222e6b4c465ed8caa2bbabe1b2305aebc64bfa
  - `international_standardized_profile.yaml` sha256 a8dec21f453a340c83dbfc8eee1d8dd6a1a9b146adeb946b060cb3aa7d958305
  - `international_workshop_agreement.yaml` sha256 9cc609f9119f8e9ba86a88133afb99e42aab2070a126c4d1a4a8d408bd8af63b
  - `pas.yaml` sha256 86ebc7c8b7a5f60984fa4c132b9b0dbd937f140930d2061dab337f0a7efedb36
  - `recommendation.yaml` sha256 c5f30951ac38e8fbf3dce994463e3722da13ca07e43438784f7ea075ff1ed2f5
  - `tc_document.yaml` sha256 623087bce541899908044d2a3b749355717284ae736e416e9638b0ad65704428
  - `technical_report.yaml` sha256 ae5da6ceca262537e7f8d7e319943b77f0dfe1764947f0285804e36c05015159
  - `technical_specification.yaml` sha256 d3ce9d656e52eff8bf56efbab4c5ea6779ee18ffa4c2b35176276540bd132b69
  - `technology_trends_assessments.yaml` sha256 3c9c482f1cf9e8aa7b6fb6339163712373c24bdd55243692c640b28b97507eeb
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
  - `circular.yaml` sha256 9644471359600bb171b3db05f89b3834218af248105aed604f33f9a90d77c4af
  - `commercial_standard.yaml` sha256 6a9db4f5376be60de7594e80a363fb7bd66ab243004c09d4554b79b48950c0b5
  - `commercial_standard_emergency.yaml` sha256 c2a868401ee47c38208e240cc27b7774116db335aeebed5477a21a7a9d8f865e
  - `commercial_standards_monthly.yaml` sha256 c719ceeac51dca947ad1534793c389d698bc467c00ebb1cd3a556eaf82f7220a
  - `crpl_report.yaml` sha256 1efb513903ebba3cfb9f0d828654c2b941f2685c7a20c27c57a24e17f6db0eb5
  - `federal_information_processing_standards.yaml` sha256 b22b443d5e173e35095189b4078d11f3a1591ca72c534788916ee744e0f53e65
  - `grant_contractor_report.yaml` sha256 ce1df473f299cd11fe829ab0ac085741cc8292d7370c50ad862aaad9af11f075
  - `handbook.yaml` sha256 78c34c7f9a49a997658de99f7b173a111a9ac13577292db6884776472888b3d0
  - `identifier.yaml` sha256 42b802c0b8c41e4255c6945fe2d2c0cca58386bfe595229f9d8ad6effa733d47
  - `interagency_report.yaml` sha256 d7efbde2e352d5f6625680104af7b574fb32b7ac14e4507bfd0ec3f776cd7280
  - `letter_circular.yaml` sha256 cddb43dbe288ada510a49047fc2b05b67c060620270ec3cc3c316e92fb2a406f
  - `miscellaneous_publication.yaml` sha256 ecdf03649453ad5c103a95de48591ec4f27784529803a5103f503e0d53ec8566
  - `monograph.yaml` sha256 d731be99038b2c1a0f80e7c582cf002ce019afefc34e8ac9d4cb9d150937a159
  - `ncstar.yaml` sha256 32190cb85bf977ad511db422aa90cbb033dc4762a3c9f3c812bbdce089f9b233
  - `nsrds.yaml` sha256 11e0d6a88c232fb6c706321b2e07a60ef11fc72c9ab253a968e6f225613d4a7a
  - `owmwp.yaml` sha256 e620ac38a5e1bd6cf7e5891f9998a5fa6739a270e388236badc5906d6c74390c
  - `report.yaml` sha256 0092567449a30f99e344067731f45a9c2593c868a4e9486a007cd072142c360d
  - `special_publication.yaml` sha256 e9a521d3250003db2732e603bd16a68f19695b8571a09f66c36ac52d0048eb15
  - `technical_note.yaml` sha256 fde1f8a4bdbd7f29407e8ac5c29342a2e2529dd8438c509bb2b055b8fb91bfc2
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
  - `_normalization.yaml` sha256 b286e21c07d17e2df480d71b76bc3987f9ded61cd73863cb3e5c17051ab6eb36
  - `_status.yaml` sha256 da8b5c732041f6936d83e8f046b33824cea9c87e149da4d107ae8efd143a050f
  - `identifier.yaml` sha256 eb16288a563f789cd18709084d2f581d792f5bbfcc5a6341f36a397903deaf73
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
