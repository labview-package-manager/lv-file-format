# Third-party notices and format references

The readers and writers in this crate were informed by the projects below.
They were consulted as descriptions of the file formats. No third-party
implementation code, substantial text, or binary fixtures are copied into the
crate. Its tests use synthetic data; the WireLint repository's tests also use
project-created LabVIEW files. Existing external LabVIEW fixtures were checked
read-only during development.

The XML library and class examples referenced by the atlas are maintained in
WireLint's fixture corpus: [FixtureLibrary.lvlib](https://github.com/felipefoz/wire-lint/blob/main/tests/fixtures/quality/support/control-neutral/FixtureLibrary.lvlib)
and [FixtureClass.lvclass](https://github.com/felipefoz/wire-lint/blob/main/tests/fixtures/quality/support/class-neutral/FixtureClass.lvclass).

| Project | License | Used for |
|---|---|---|
| [pylabview](https://github.com/mefistotelis/pylabview) (Mefistotelis) | MIT, see its [license](https://github.com/mefistotelis/pylabview/blob/master/LICENSE) | Primary format authority: container, blocks, heaps, type descriptors, link records, paths |
| [pylavi](https://github.com/marcpage/pylavi) | Public domain | `LVSR` flag semantics, `BDPW`, container invariants |
| [labview-mcp](https://github.com/Zuehlke/labview-mcp) | MIT, see its [license](https://github.com/Zuehlke/labview-mcp/blob/main/LICENSE) | Measured corrections, connector-pane tables, heap and diagram research |
| [lvpm](https://github.com/labview-package-manager/lvpm) | MIT OR Apache-2.0 | Link-section and `PTH0` layouts, writable container behavior |
| [lvkit](https://github.com/pragmatest-dev/lvkit) | Apache-2.0, see its [license](https://github.com/pragmatest-dev/lvkit/blob/main/LICENSE) | Cross-check of the free-label and owned-label distinction; saved tags, heap format 3, text records, reentrancy, window behaviour, link flags and refnum evidence |

The current research and attribution guidance is in this repository's
[contributor guide](CONTRIBUTING.md). The historical shared-crate decision is
recorded in
[WireLint decision 0050](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0050-shared-labview-format-crate.md).
Reference repositories are research aids only and are never dependencies.
Each section below names the sources behind one area of the crate. Where a
finding is the project's own, or differs from a source, the section says so.

## RSRC container, save record, and versions

Source: pylabview.

- [`LVrsrcontainer.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVrsrcontainer.py):
  format-3 RSRC headers, block-info tables, and resource file-type identifiers.
- [`LVblock.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVblock.py):
  block and section offsets and the `LVSR` save-record layout.
- [`LVinstrument.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVinstrument.py):
  the `viFlags2` word and `SourceOnly` bit 10, and the `instrState` word at
  `LVSR` offset 24 with `DebugCapable` bit 9.
- [`LVmisc.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVmisc.py):
  LabVIEW version-word encoding and its components.

These were consulted, including a locally vendored copy inside labview-mcp, on
2026-11-17.

## Description strings (`STRG`)

pylabview's description of `STRG` resource sections, and the LabVIEW string
layouts in `LVblock.py` and `LVmisc.py`.

## `LVSR` flags, `BDPW`, and VI type

pylavi's
[`TypeLVSR`](https://github.com/marcpage/pylavi/blob/main/pylavi/resource_types.py)
and [validation logic](https://github.com/marcpage/pylavi/blob/main/pylavi/validate.py)
were consulted on 2026-11-18 alongside pylabview.

- **Debug capability.** pylavi's debuggable mask additionally includes
  instrument-state bit 30, which pylabview labels unknown. The crate's
  `debugging_enabled` tests pylabview's documented bit 9 only.
- **Breakpoints.** pylavi's `TypeLVSR.BREAKPOINTS_SET` is word 5 with mask
  `0x20000000`, which is bit 29 of the instrument-state word. pylabview leaves
  that bit unknown. The crate follows pylavi's explicit breakpoint label rather
  than deriving breakpoint presence from debugging capability.
- **Password.** pylavi's
  [`TypeBDPW.has_password`](https://github.com/marcpage/pylavi/blob/main/pylavi/resource_types.py)
  compares the first `BDPW` hash with the empty-password marker. The crate
  exposes that interpretation without exposing the hash.
- **Automatic error handling.** pylavi's
  [`TypeLVSR.AUTO_ERROR_HANDLING`](https://github.com/marcpage/pylavi/blob/main/pylavi/resource_types.py)
  is `viFlags2` word 1, mask `0x20000000`. Applicability uses pylabview's
  `LVinstrument.py` definitions of `LVSRData.viType` (big-endian 16-bit field at
  offset 34), `VI_TYPE.Global` (`4`) and `VI_TYPE.Polymorph` (`11`).
  labview-mcp's offline evaluation reported that these non-executable VI kinds
  can carry the flag.

Which of these bits are authoritative is not settled for every flag; see the
open items in decision 0050.

The `BDPW` hash recomputation (`password_hash.rs`) follows pylabview's `BDPW`
class in `LVblock.py` (`recalculateHash1`, `recalculateHash2`, `scanForHashSalt`),
its `LIBN` block, and the `getContentHash` methods of its heap blocks. The
bounded salt search and the refusal of files whose hashes do not verify follow
lvpm's `separate_compiled_code`, `find_salt` and `heap_hash` in `src/linkfix.rs`
(MIT OR Apache-2.0, revision `911eed8`), reimplemented here; the lvpm license is
reproduced below. The formulas were checked against LabVIEW 24.0 files saved by
LabVIEW (decision 0050, Part 2).

## Gap research: full `LVSR` layout, descriptor catalog, and `FPHP`/`BDHP`

Consulted on 2026-12-21 in the existing `.reference-repos/` clones, without
pulling or cloning anything new: pylabview `bc31b96` (2026-11-26), pylavi
`55acb23` (2026-11-19), labview-mcp `5d97fa3` (2026-12-15) and lvpm `5aadaf9`
(2026-12-13). lvkit was cloned for a later pass (see below).

- **`LVSR` field map and sizes.** pylabview's `LVSRData` in
  [`LVinstrument.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVinstrument.py)
  gave the field names, offsets and widths, and `LVSR.parseRSRCSectionData` and
  `expectedRSRCSize` in `LVblock.py` gave the per-version gates and the 68, 96,
  120, 136, 137 and 144-byte sizes. Its `VI_EXEC_FLAGS`, `VI_FLAGS2`,
  `VI_IN_ST_FLAGS`, `VI_FLAGS0C`, `VI_FLAGS12`, `VI_FP_FLAGS`,
  `VI_BTN_HIDE_FLAGS` and `VI_TYPE` enumerations gave the bit names and the
  `viType` values. The atlas records these as pylabview's names, not as
  verified meanings.
- **Cross-checks.** pylavi's `TypeLVSR` masks (`resource_types.py`) agree with
  pylabview on the `execFlags` bits for suspend-on-run, library lock, run on
  open, and the reentrancy combination, on `viFlags2` bits 17 (inline), 24
  (clear indicators) and 29, and on `instrState` bit 9. They disagree on
  `viFlags2` bit 2 (pylavi: save for previous; pylabview: `SystemVI`). pylavi
  alone assigns `instrState` bits 29 and 30 and reads the word at offset 116 as a
  breakpoint count; pylabview calls that word `field74`.
- **Measured values.** labview-mcp's
  [`docs/vi-execution-settings.md`](https://github.com/Zuehlke/labview-mcp/blob/main/docs/vi-execution-settings.md)
  reports its own LabVIEW measurements (2026-11-11 and 2026-11-29): the
  reentrancy combinations, `InlineStg` values 1 and 2, priority values 0, 1 and 5
  with the +1 VI Server mapping, the preferred-execution-system readback, the
  window-behaviour bit combinations, and that suspend-when-called is
  `execFlags` bit 12 rather than a breakpoint flag. These are labview-mcp's
  measurements on its own files; they were not repeated here.
- **Descriptor catalog.** `TD_FULL_TYPE`, `TD_MAIN_TYPE`, `TYPEDESC_FLAGS` and
  the descriptor classes in pylabview's
  [`LVdatatype.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVdatatype.py),
  and `REFNUM_TYPE` in `LVdatatyperef.py`, for type codes, body layouts and
  version gates. Version gates there use a stage argument (1 development, 2
  alpha, 3 beta, 4 release) from `isGreaterOrEqVersion` in `LVmisc.py`.
- **`FPHP` and `BDHP`.** pylabview's `HeapVerP` reader describes them as an
  uncompressed `u32` length followed by that many content bytes, specific to
  LabVIEW 7 beta and older. Its `BDPW.recalculateHash2` chooses the heap in the
  order `BDHc`, `BDHb`, `BDHP`, as this crate's `password_hash.rs` does. The
  heap content grammar was not documented by any of the references. The use of
  `BDHP` and `FPHP` as heap names in LabVIEW diagnostics (for example
  "Insanity detected in heap BDHP") comes from labview-mcp's crash-signature and
  AIXML notes; pylabview's `LIbd` and `LIfp` classes use the same identifiers
  for their link lists.
- **Heap tags.** `SL_CLASS_TAGS`, `OBJ_FIELD_TAGS`, the per-class tag lists,
  `CLASS_EN_TO_TAG_LIST_MAPPING`, the `NODE_*_TAGS_LIST` content-kind lists, the
  node header and variable-width field readers in pylabview's `LVheap.py`,
  `LVblock.py` and `LVmisc.py`, summarised in `docs/heap-tags.md`. The
  identifiers the crate already used (classes 18, 19, 22 and 27; fields 172,
  283, 571 and 589) match.
- **Link kinds and save information.** `newLinkObject` and the `LinkObj*` classes in
  pylabview's `LVlinkinfo.py` gave the 113 kind identifiers, their class names,
  which kinds have no tail reader, and the nested save-information groups
  (`BasicLinkSaveInfo`, `VILinkRefInfo`, `TypedLinkSaveInfo`,
  `OffsetLinkSaveInfo`, `HeapToVILinkSaveInfo`) with their version gates.
- **Paths.** pylabview's `LVPath0` and `LVPath1` in `LVclasses.py` (the latter
  handles both `PTH1` and `PTH2`) and lvpm's `decode_pth0` in
  `crates/lvpm-core/src/linker.rs` for kinds, symbolic roots and drive handling.
  labview-mcp's `docs/offline-audit-evaluation.md` and
  `docs/lvlib-lvclass-structure.md` measured that a relative path is relative to
  its storing file and that each leading empty component means up one level.
  The `PTH0` kind-3 UNC label is this crate's mapping, not a reference's.
- **`BDPW` `hash_2` boundary.** pylabview's `hasHash2` docstring says the field
  was tested absent in 7.1 and present in 8.6 beta 7. The `>= 8.0` condition is
  its code, so the build where it first appears is not established.

- **Native XML conventions.** labview-mcp's `docs/lvproj-structure.md` (65 project
  files) and `docs/lvlib-lvclass-structure.md` (318 library and class files) gave
  the item types, containment, URL resolution, scope enumeration, friends list,
  inheritance representations and the six-bit string encoding. Its counts are
  its own measurements and were not repeated; its lvlib summary still lists
  scope value 4 as open after correcting it to Community earlier in the same
  document.
- **Default data, type map and pictures.** `TM80` and `DFDS` in pylabview's `LVblock.py` and
  `TM_FLAGS` in `LVdatatype.py`, and lvkit's sections on where constants and control
  defaults live, the pre-8.6 type map, the table of front-panel DCOs, `DSIM` and `PICC`.
- **Icons.** pylabview's `ICON`, `icl4`, `icl8` and related classes and palette
  tables in `LVblock.py` and `LVmisc.py`, and labview-mcp's `docs/class-icons.md`
  (reader and writer palettes, the `NI.Lib.Icon` encoding and payload, icon-editor
  layers). The payload offsets and the 24.0 observations are this project's own
  reading of WireLint's fixtures.
- **Encoded XML properties.** labview-mcp's `docs/lvclass-creation.md` (sections 2, 10h and
  10i), `scripts/pylv-class-privatedata.py` and `src/LabVIEWMCP/Infra/ClassGeneology.cs` for the
  envelope, the private data control and the mutation history layout; its `docs/class-method-tooling.md`
  for the type definition wrapper. The crate's six-bit decoder and envelope splitter are written
  from that description and checked against WireLint's fixtures; no code was copied.
- **Class history and hierarchy.** labview-mcp's `ClassGeneology.cs` and its class fixtures
  (`tests/LabVIEWMCP.Tests/Fixtures`, read in place with the hierarchy example, not copied) for the
  history layout; the parent trailer, the class-name strings after it and the search from the end
  are this project's reading of 31 of those classes and 2 WireLint classes.
- **Fixture corpus.** WireLint's project-created fixtures were read in place with a
  survey example (`examples/survey.rs`) and not copied. They are all LabVIEW 24.0
  files; observations are labelled as such in the atlas.

- **lvkit pass.** Consulted on 2026-12-21 at revision `e65702c` (2026-12-19) in
  `.reference-repos/lvkit`, mainly its `docs/_internal/design/labview-binary-format.md`
  and `src/lvkit/parser/saved_tags.py`. It describes itself as built from
  pylabview output and public NI documentation (its `PROVENANCE.md`); facts here are
  its corpus findings, restated without copying text or code. They gave the `VITS`
  layout, heap format 3 (`FPHc`/`BDHc`), the `TRec` layout, the pre-9.0 `DTHP`
  pool, the reentrancy rule, the verified `viType` codes, the conflicting window
  behaviour reading, link flag bit 2 and the pre-8.6 heap-to-VI `u32`, Function
  descriptor flag bits and the user-defined and generic refnum bodies. Its counts
  are its own measurements and were not repeated.

Where the references could not settle a field, the atlas keeps it as a named,
opaque span instead of naming a meaning. Disagreements and open questions are
listed in [docs/research-register.md](docs/research-register.md).

## Link sections and flattened paths

- pylabview's [`LVlinkinfo.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVlinkinfo.py)
  (`VILB`, the VI-to-library link) and `LinkObjRefs` in `LVblock.py`, plus the
  `IUVI` basic, typed, and offset link layouts in `LVlinkinfo.py`, and the
  qualified-name and type-index encodings in `LVmisc.py`.
- pylabview's `LVclasses.py` for the `PTH0` component format.
- The `VITS` tag layout (`src/vi_tags.rs`): a `u32` count, `u32`-length names,
  and per-variant length words from LabVIEW 15.0. pylabview's `VITS` class in
  `LVblock.py` describes the layout, and lvpm's `tag_source_only` in
  `src/linkfix.rs` (MIT OR Apache-2.0, revision `911eed8`) measured the version
  split and the source-only tag's value bytes. The `false` encoding was read from
  the project's own fixture `separate-compiled-code/embedded.vi`.
- `OwnedRsrc::remove_blocks` and `add_block` rewrite the block-info list laid out
  in pylabview's `LVrsrcontainer.py` and the pylabview wiki's `RSRC-Format.md`.
  The rewrite is a Rust port, in this crate's types and error conventions, of the
  algorithm of lvpm's `edit_blocks` (`src/linkfix.rs`, revision `911eed8`), used
  under the MIT license reproduced below.
- The list of link kinds without position-dependent padding (`NO_PAD_KINDS` in
  `links.rs`) is ported from lvpm's `NO_PADS` constant in `src/linkfix.rs`
  (MIT OR Apache-2.0, revision `911eed8`), where it was derived from
  pylabview's `LVlinkinfo.py`. Only the list of four-letter kind identifiers is
  taken; no code is copied.
- lvpm's
  [`deptree.py`](https://github.com/labview-package-manager/lvpm/blob/master/tools/linkfix/deptree.py)
  and [`linkobjs.py`](https://github.com/labview-package-manager/lvpm/blob/master/tools/linkfix/linkobjs.py)
  for `LIvi` linker sections and bounded `PTH0` paths.
- labview-mcp's offline file reader and its evaluation of saved VIs, for the
  file-relative base and empty-component semantics of a VI's owner path, and for
  the library member URL interpretation (checked against its saved-library
  fixtures; read-only).
- labview-mcp's `experiments/aixml-without-grpc/FINDINGS.md` section 4a, which
  describes saved subVI slots and terminal flags.
- pylavi's `data_types.py` and labview-mcp's `aixml2vi.py`, for flattened path
  records and heap identifiers.

## Heaps: bookmarks, labels, attachments

- pylabview's `HeapVerb` in `LVblock.py`, the heap tags in
  [`LVheap.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVheap.py),
  and the variable-width fields in `LVmisc.py`.
- The distinction between free labels and owned labels was checked against
  lvkit's block-diagram parser.
- The `attachment` class and the `attachment` and `attachedObject` fields in
  `LVheap.py`. The saved label-to-attachment-to-object UID chain, and the
  distinction between floating and arrowed comments, were checked against
  labview-mcp's `docs/diagram-layout.md` and `docs/pylabview-comments.md`.

## Terminal style

The `fPTerm` class and `objFlags` field identifiers come from pylabview's
`LVheap.py`: `SL_CLASS_TAGS.SL__fPTerm` (value 22) and
`OBJ_FIELD_TAGS.OF__objFlags` (value 172, a standard variable-length integer
field). Neither `LVheap.py` nor `LVparts.py`'s `OBJ_FLAGS` enum documents which
bit selects icon-style versus data-type-style terminal display; `LVparts.py`
lists it as `OFFBit26 = 1 << 26  # unknown`.

That bit's meaning is this project's own finding, from original experimentation
on 2026-11-20. Two pairs of minimal VIs (one numeric control; one string and one
numeric control) were saved with a terminal's **View As Icon** state toggled,
then compared using pylabview's `readRSRC.py -x` extractor, used only as a
read-only research tool and never vendored or added as a dependency. The only
consistent difference on the terminal's `objFlags` field was bit `0x04000000`,
set for icon style and clear for data-type style. It was corroborated by the
terminal's recorded bounding box (an icon-sized square versus a narrow
data-type glyph) across both a numeric and a string control. Only pylabview's
tag and field numbering scheme was consulted.

## Type descriptors and the connector pane

- pylabview's [`LVblock.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVblock.py):
  the `CONP` block's single type index, and the zlib-coded `VCTP` consolidated
  type pool with its flat Type Descriptor and top-level index lists.
- pylabview's [`LVdatatype.py`](https://github.com/mefistotelis/pylabview/blob/master/pylabview/LVdatatype.py):
  `TD_FULL_TYPE.Function` (code `0xF0`) and `TDObjectFunction`'s `pattern`
  field, and the `PolyVI` (`0xF2`) and `Cluster` (`0x50`) type codes.

None of these document what a `pattern` value means. The mapping from a
`pattern` value to one of LabVIEW's 36 named connector pane patterns came from
labview-mcp's `docs/connector-pane-patterns.tsv` and
`docs/connector-pane-typecodes.tsv`, harvested from a real LabVIEW installation
via VI Server sweeps and pylabview-based extraction of sampled `vi.lib` VIs. Only
the pattern names and terminal counts are reproduced, not the per-terminal slot
geometry or sample VI names, and that name table lives in WireLint, not in this
crate. For pane-less VIs, labview-mcp's `docs/offline-audit-evaluation.md` and
`LvFileAudit.ConnectorPane` report `PolyVI` (`0xF2`) and `Cluster` (`0x50`)
descriptors for polymorphic and global VIs. See WireLint's
[decision 0024](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0024-connector-pane-pattern-rule.md) for how
the raw `pattern` field maps to a pattern offset.

## Default data and front-panel values

- pylabview's descriptions of `VCTP`, `DTHP`, Type Descriptor references and
  labels, the heap tags `OF__DefaultData`, `OF__typeDesc` and `SL__fPDCO`, and
  serialized DataFill values, in `LVblock.py`, `LVdatatype.py`, `LVheap.py`, and
  `LVdatafill.py`.
- labview-mcp's `experiments/pylabview/FINDINGS.md` (sections 3.16 to 3.19)
  independently reported that heap `DefaultData` holds terminal values.
- That `FPHb` is the source for front-panel defaults was confirmed with the
  project's own probe VIs; see WireLint's
  [decision 0027](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0027-typed-default-data-reader.md) and
  [decision 0030](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0030-front-panel-defaults-from-source-heap.md).
- The front-panel name-label reader uses pylabview's `OF__ddo`, `OF__partsList`
  and `OF__partID` tags in `LVheap.py` and `PARTID.NAME_LABEL` in `LVparts.py`.
- The scalar diagram-string reader uses pylabview's `SL__bDConstDCO`,
  `SL__stdString` and `OF__ConstValue` in `LVheap.py`, and labview-mcp's
  `experiments/pylabview/FINDINGS.md` section 3.19.

## Diagram graph

pylabview's UID and class attributes, object class and field IDs, and signed
heap integer representation in `LVheap.py`. labview-mcp's
`experiments/pylabview/FINDINGS.md` section 3 and
`experiments/aixml-without-grpc/FINDINGS.md` describe symbolic terminal
connections, fan-out, and structure boundaries. Tests use synthetic data.

## lvpm license

Applies to the ported `edit_blocks` algorithm, the `NO_PAD_KINDS` list, and the
`BDPW` salt search and verification flow.

```text
MIT License

Copyright (c) 2026 the lvpm contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Palette menus (`.mnu`)

pylabview names the `LMNU` file type (`FILE_FMT_TYPE.MenuPalette`) and defines
`CPST` as a string list with a 4-byte count and 1-byte string lengths.
labview-mcp's `PaletteIndex.cs` documents that a `.mnu` is an `RSRC`/`LMNU`
resource, that item names are length-prefixed strings, and that `PTH0` records
name the containers in which items are looked up. The reader's `CPST` and
`LPTH` support follows these two sources; it has not been checked against saved
files in this repository.

## Rust dependencies

The crate uses `flate2` for zlib coding, `roxmltree` for XML parsing, and, behind
the default-on `md5` feature, `md-5` (RustCrypto) for the `BDPW` hashes. Each
dependency retains its own license; versions are recorded in the workspace
`Cargo.lock`.
