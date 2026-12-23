# Format research register

This register tracks disagreements between the reference projects and the
questions this repository has not settled, so each can be investigated later.
It does not describe verified behavior; the [format atlas](index.md) and the
[format definitions](definitions/) do. Source names are the reference projects
listed in [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md). Entries were
compiled on 2026-12-21 from the local `.reference-repos/` clones and were not
checked against LabVIEW-saved fixtures.

When an entry is resolved, move the evidence into the atlas and notices and
delete the entry here.

## Disagreements between sources

| ID | Area | What differs | Current handling | How to resolve |
|---|---|---|---|---|
| D1 | `LVSR` `viFlags2` bit 2 | pylabview names it `SystemVI`; pylavi uses it as "save for previous" | Atlas marks the bit disputed; no accessor | Save the same VI with and without "Save for Previous Version" and diff the word; check a system VI such as one in `vi.lib` **Fixture evidence:** bit 2 is clear in all 11 labview-mcp fixtures written by LabVIEW 2026's Save for Previous Version (15.0 and 19.0) and in all 53 WireLint 24.0 files, so neither reading is supported by a file that should carry the flag if it meant "saved for previous". |
| D2 | Breakpoints | pylavi: `instrState` bit 29 is "breakpoints set", bit 30 also counts as debuggable, and offset 116 is a breakpoint count. pylabview and labview-mcp: breakpoint-like state is `execFlags` bit 12 meaning "suspend when called" | Crate keeps `has_breakpoints` (bit 29, single source) and adds `suspend_when_called` (bit 12, measured) | Save VIs with a real breakpoint, with suspend-when-called, and with neither; compare bits 29, 30, offset 116 and `execFlags` bit 12 **Fixture evidence:** in the WireLint corpus (24.0) bit 29 and an offset-116 value of 1 occur together on the single no-breakpoints fixture, `execFlags` bit 12 is never set, and bit 30 is set on every file including one with bit 9 clear, so bit 30 cannot mean debug capability there. Still open: whether that fixture really holds a breakpoint, checked in LabVIEW. |
| D4 | `execPrio` range | pylabview expects 0..4; labview-mcp measured 5 for subroutine with `execFlags` bit 17 | Atlas lists 0, 1 and 5 | Measure values 2, 3 and 4 against the VI Server priority names |
| D5 | Type code 0x33 | pylabview names it Picture; this crate reads its defaults as length plus bytes alongside 0x30 | Atlas notes both | Find a LabVIEW-saved picture control and compare its descriptor and default data |
| D6 | `PTH0` kind 3 | The crate maps it to UNC by analogy with the `unc ` tag. pylabview says kinds can be 0..3 but has seen only 0 and 1; lvpm treats values above 2 as unknown | Atlas labels it "crate mapping only" | Find or create a `PTH0` with kind 3 (a UNC path) and read its record **Fixture evidence:** none of the 48 `PTH0` records in the 24.0 corpus has kind 2 or 3. |
| D7 | Heap block by release | pylabview comments associate `BDHP` with LabVIEW 5 to 7 beta, `BDHb` with 7 and 8, and `BDHc` with 10 to 12. labview-mcp and this crate handle current LabVIEW files that carry `FPHb` and `BDHb` | Atlas does not assert a release range for any heap variant | Survey which heap blocks files saved by 7, 8.6, 2010, 2014 and 2020+ contain **Fixture evidence:** all 53 WireLint fixtures (24.0) carry `FPHb` and `BDHb` and no `FPHP`, `BDHP`, `FPHc` or `BDHc`, so the pylabview era comments do not describe 24.0. **lvkit evidence:** it decoded all 816 `BDHc`/`FPHc` blocks of 408 VIs saved by 8.6 and found `BDHb` in files saved by 7 and by 21.0, so format 3 is at least in 8.6; pylabview's 10 to 12 comment is not reproduced, and the full range is unmeasured. |
| D8 | lvpm `PTH0` encoder comment | Its comment says a `u32` component count, while its decoder reads a `u16` kind and a `u16` count; the bytes agree for kind 0 | None needed | None; recorded only so the comment is not copied |
| D9 | `LVSR` window behaviour bit 10 | labview-mcp measured floating as bits 1 and 10 set and floating with auto-hide as bit 1 alone, and writes bit 1 without bit 9. lvkit read 7,585 VIs, found bits 1 and 9 always equal and no file with one float bit, and reads bit 10 as auto-hide | Atlas lists both tables and marks bits 9 and 10 disputed | Toggle Behavior in the VI Properties dialog of a real VI, save, and diff the word; check whether a file with only bit 1 loads |
| D10 | `viType` labels | lvkit says pylabview's own labels for the stored code are wrong, although its enum matches the codes lvkit verified (2, 4, 6 and 11) | Atlas lists pylabview's names and notes the four verified codes | Reproduce with the pylabview version lvkit used |
| D11 | `icl8` palette | pylabview paints index 0 as F1F1F1 and the ramp indices 215 to 254 as Mac OS ramps; labview-mcp measured white at index 0 in LabVIEW's icon data and found LabVIEW's reader shows the ramp entries as web-safe pairs while its writer uses the Mac table | Atlas gives both and notes the 140 of 1,024 pixel difference | Compare LabVIEW's Get Icon read-back with the file indices for an icon using each ramp index |

## Evidence from the WireLint fixture corpus

A read-only survey of the 53 binary files (52 `.vi` and one `.ctl`) under
WireLint's `tests/fixtures`, all saved by LabVIEW 24.0, was run with
`cargo run --example survey -- <directory>`. The fixtures are not copied into
this repository. They were built for WireLint rules, not as a format sample,
so they cannot test older releases, `PTH1`, `PTH2` or most link kinds.

Results that support the atlas:

- `LVSR` is 160 bytes in every file. Beyond pylabview's 144-byte layout, the
  digest at offset 144 is the MD5 of the empty string, `inlineStg` is 1, the
  padding at 137 is zero and the word at 140 is `0xFFFFFFFF`.
- `viFlags2` bit 10 is clear exactly on the two fixtures built as embedded code.
- `execFlags` bit 13 is set on the protected fixture, bit 20 on the control, bit
  0 on broken VIs and bit 31 on both polymorphic VIs.
- `BDPW` is 48 bytes wherever present, and `hash_2` is present.
- Absolute `PTH0` paths start with `<vilib>`; relative ones have one or two
  leading empty components, as labview-mcp measured.
- Only `VILB`, `IUVI`, `VIVI`, `VIPI`, `FPPI` and `DDPI` link kinds appear.
- Type descriptors use only flag bit 6 and these type codes: 0x00 to 0x03,
  0x05 to 0x07, 0x21, 0x30, 0x32, 0x50, 0x60, 0x64, 0x70, 0x80 and 0xF0 to 0xF2.

Results that update an open entry are appended to the entries below.

## Unknown or unverified

### `LVSR`

| ID | Question | Sources | Notes |
|---|---|---|---|
| U1 | Meaning of `field0C` (all bits except 2), `flags10`, `execState`, `field28`/`field2C`/`field30`, `field4C`, `field50_md5`, `field70`, `field78_md5` | pylabview names the widths only | Diff VIs differing in one setting at a time; check whether `execState` equals the live VI Server property **Fixture evidence (24.0):** `execState` is 0 only on the 5 files whose `execFlags` mark them broken, so it matches the live ExecState (0 bad, 1 idle). `field0C` is `0x4`, `flags10` is `0x3`, `field4C` is 0 and `field70` is 0 in every file; the 12 bytes at offset 40 are zero in every file. |
| U2 | Inputs of `libpass_md5`, `field50_md5`, `field78_md5` and `viSignature` | pylabview calls them MD5 or hash; no formula | Compare against the `BDPW` hash inputs; vary the library password **Fixture evidence:** `libpass_md5` is the MD5 of the empty string in every file; `field50_md5` and `field78_md5` are zero on the 5 files with a zero `viSignature` and otherwise one value is shared by 22 files while the rest are distinct. |
| U3 | Polarity of `buttonsHidden` and of `frontpFlags` bit 7 | pylabview describes display settings, but names the first "hidden" | Toggle the toolbar button settings and diff **Fixture evidence:** `buttonsHidden` is `0xbc` for the two globals and the control and 0 elsewhere; `frontpFlags` is `0x1f` in every file; neither answers the polarity question. |
| U4 | `execPrio` values 2 to 4, `prefExecSyst` values 1, 2 and 4, `inlineStg` value 0 | labview-mcp measured only some values | Measure each dialog choice |
| U5 | Release boundaries for each `LVSR` field group (7.0, 8.0, 10.0 release, 14.0, 15.0) and the 120-byte size | pylabview code gates and size comments, not measurements | Needs LabVIEW-saved fixtures around each boundary; the roadmap already requires them **Fixture evidence:** every fixture was saved by 24.0 and every `LVSR` is 160 bytes, so the corpus cannot test any older boundary. Files saved by 7.1, 8.x, 10.0, 14 and 15 are needed. |
| U6 | The crate reads `inlineStg` by payload length, not by saved version | Crate behavior | Decide whether to gate by version once U5 is settled |

### `BDPW` and heaps

| ID | Question | Notes |
|---|---|---|
| U7 | First build that stores `hash_2` | Absent in 7.1 and present in 8.6 beta 7 per pylabview; `>= 8.0` is its code condition |
| U8 | Content grammar of `FPHP` and `BDHP` | No reference documents it. `FPHc` and `BDHc` are now described by lvkit (tree, data block and chains) but the crate does not decode them |
| U9 | Other heap identifiers pylabview lists: `FPHT`, `FPHX`, `FPHB` | Not handled by the crate; nothing says if files exist |
| U10 | Whether LabVIEW diagnostics naming "BDHP" for `BDHb` files reflect an internal heap name only | Inferred from labview-mcp crash notes and link-list identifiers **Fixture evidence:** in the 24.0 corpus `LIbd` lists carry the identifier `BDHP`, `LIfp` lists `FPHP`, `LIds` lists `VIDS` and `LIvi` lists `LVIN` (or `LVCC` for a control), while the heap blocks are `BDHb` and `FPHb`, so the `BDHP` and `FPHP` names are link-list identifiers there. |
| U26 | Meaning of most of the ~800 field tags and 385 classes in `docs/heap-tags.md` | Names only; no value layouts. The same field number can name different fields under different classes, and pylabview's class-specific lists cover only some classes |
| U27 | Whether tag and class numbering is stable across releases | pylabview's lists accumulate names across versions without recording when each appeared |

### Type descriptors

| ID | Question | Notes |
|---|---|---|
| U12 | Refnum bodies for each reference kind | Only the `u16` kind is mapped **lvkit evidence:** kinds 21 and 29 and the generic VI Server `CtlFlags` word are documented in the atlas; the bodies of the other kinds remain unmapped. |
| U13 | Descriptor flag bits 0 to 5 and 7; main types 8 and 0xF | pylabview marks them unknown **Fixture evidence:** across 433 descriptors in the 24.0 corpus only flag bit 6 was ever set. |
| U14 | Bodies for tag, measure data, fixed-point, external data, block variants and `String2` (0x31) | Exist in pylabview classes; not summarised in the atlas lvkit found type codes 0x73 and 0x74 (taken to be set and map) that pylabview does not name. |
| U15 | Version gates in pylabview (8.0 development stage, 8.0 beta, 8.2 beta, 8.0 release stage, 10.0 alpha) | Code conditions; their stage arguments were read from `isGreaterOrEqVersion` |
| U16 | Type-map flags in `TM80` | pylabview lists names with several guesses; not in the atlas |
| U17 | Label location | Heuristic search of the last 256 bytes in both pylabview and this crate; no schema |

### Paths and links

| ID | Question | Notes |
|---|---|---|
| U18 | Where `PTH1` and `PTH2` appear, and how they differ | pylabview parses them with one class and no reference separates them **Fixture evidence:** the 24.0 corpus contains only `PTH0` records (no `PTH1`, `PTH2` or zero-length records). |
| U19 | Text encoding of component bytes | pylabview uses the VI's text encoding setting |
| U20 | Whether empty components mid-path mean anything | labview-mcp measured leading ones only |
| U21 | Complete list of symbolic roots (`<vilib>`, `<userlib>`, `<instrlib>`, others) | lvpm maps three and keeps the rest as other |
| U22 | Tails of the 111 link kinds this crate does not decode | pylabview has no reader for 65 of its 113 kinds and only partial readers for some of the rest; preserved only in tolerant mode |
| U24 | Meaning of the VI link reference group fields other than the library version | pylabview leaves them as unnamed fields A, 4, B, C and D |
| U25 | Whether pylabview's link version gates match the crate's (8.5 and 8.6 flag width, 14.0 packed flag byte, 12.0 typed flag word, 8.2 offset list) | The crate matches the first two; the others are not checked |

### Native XML

| ID | Question | Notes |
|---|---|---|
| U28 | Which value wins when a library item and its folder both carry `NI.LibItem.Scope` | labview-mcp found none in 3,077 inherited items |
| U29 | Whether `NI.LibItem.Scope` 3 is used by libraries | labview-mcp found none in LabVIEW 2026's own libraries |
| U30 | Inner layout of the `NI_IconEditor` layers and of the default data inside `NI.LVClass.Geneology` entries | The icon image payload and the private data control are now documented; layer data and flattened defaults are not |
| U31 | Real-time, FPGA and other project targets, and build specification property sets beyond EXE and packed library | Outside labview-mcp's corpus |
| U32 | Round trip of an auto-populating folder | labview-mcp constructed it but did not round trip it |
| U33 | Release boundaries of the XML conventions | labview-mcp's corpus spans 2019 to 2026 and the fixtures 19.0 and 24.0; the parent-representation boundary is placed between 17.0 and 20.0 |
| U34 | Internal disagreement in labview-mcp: its lvlib summary lists scope value 4 as unestablished although an earlier section records it as Community | The atlas follows the corrected section |

### Format 3, text records, saved tags and flags

| ID | Question | Notes |
|---|---|---|
| U35 | Release range of heap format 3 | lvkit: 8.6; pylabview comment: 10 to 12; no 9.0 file checked here |
| U36 | The 72-byte `TRec` header | Not described by lvkit or pylabview |
| U37 | `VITS` values with Set, Map or Tag descriptors, and Variants saved by LabVIEW 7 or older | lvkit does not read them. The record layout itself was confirmed on all 53 WireLint 24.0 blocks (exact end, no leftover bytes) |
| U38 | Link flag bits other than bit value 2 | lvkit documents only bit 2; the WireLint 24.0 corpus shows only 0x0 and 0x2 |
| U39 | Function descriptor flag bits 0 to 3, 9, 10, 16 and 17 | lvkit calls them unrelated to wiring and unexplained |
| U40 | Whether the pre-9.0 `DTHP` pool and `CONP` forms can reach the crate's readers | The crate reads only the 9.0 slice form |
| U41 | Whether the u32 after the heap-to-VI link flag exists for 8.6 pre-release stages | lvkit checked the 8.6.0 release stage only |
| U42 | `NI.Lib.LocalName` as a display name and the membership rule (a class or library file lists its members; a VI's `VILB` record is only its claim) | lvkit states them for libraries and classes; not in the XML atlas yet |
| U43 | `objFlags` bit meanings for owners not listed in `docs/heap-tags.md`, and the unverified In Range and Coerce and Boolean mechanical-action bits | lvkit marks them unverified or not proved; the fixtures contain no file that isolates them |
| U44 | `TM80` flag bits 3, 5, 6, 10, 12, 14, 15, 17 and the full meaning of 0 and 1 | pylabview names some with question marks; bit 1 is set on 30 of 54 entries in the 24.0 corpus, which contradicts its strip-chart guess |
| U45 | The layout of each `DataFill` by type, and the 7.1 `DFDS` default format | pylabview has no 7.1 reader; fill layouts belong to the deferred flattened-data pass |
| U46 | `defaultDataTMI` and the other fields of the front-panel DCO table | lvkit could not tie the type it names to the control |
| U47 | The `DSIM` preamble and the `PICC` header | Not decoded by lvkit; the 24.0 corpus has no `DSIM` block |
| U48 | Whether the pre-8.6 `TM80` layout boundary is 8.6.0.1 | pylabview's claim; lvkit's corpus has only 8.2 and 8.5 files |

### Deferred to a second pass

Flattened data layouts for arrays, strings and paths, and flattened class objects
(lvkit's sections on them, and the `DataFill` layouts in U45), were left for a
second pass by decision on 2026-12-21.
| U49 | The other icon blocks (`ICNsh`, `icssh`, `ics4`, `ics8`, `CURS`, `BMAP`) and the `icl4` and `ICON` palettes | pylabview only; none in the 24.0 corpus and labview-mcp measured `icl8` only |
| U50 | Which icon block wins when they disagree, and why `ICON` is missing from 7 and `icl4` from 26 of the 53 corpus files | labview-mcp and lvkit prefer `icl8`, then `icl4`, then `ICON` |
| U51 | Inner format of the `NI_IconEditor` layer data in `VITS` | 4,756 bytes in 7 corpus files; layers and editable text items not decoded |
| U52 | The 1-bit image rule and the off-cube colour choice in `NI.Lib.Icon` | labview-mcp tried many metrics without reproducing LabVIEW |
| U53 | The 25 constant bytes after the version word in every `Bin` property envelope | Identical in all 8 corpus properties and in labview-mcp's fixtures; labview-mcp copies them verbatim |
| U54 | The `Geneology` entry details: the u16 1, the zero byte after the version, the nine zero bytes in the parent trailer, and the padding rules | The full walk was confirmed on 14 of 31 labview-mcp classes and 2 WireLint classes; the parent search worked on all |
| U55 | Whether the `Geneology` layout holds for classes with typedef, cluster or array fields | labview-mcp writes only scalar-field entries and refuses the rest |
| U56 | `NI.LVClass.ParentClassLinkInfo` was not in the WireLint corpus, so its envelope and names were not checked | Older classes only (saved before 20.0) |
| U57 | Whether `Bin` properties on library items and folders share the envelope | Only class members were sampled |
| U58 | What the class-name strings after a parent trailer mean | The class's own name in two classes, six qualified names (parent chain and a template class) in an Actor Framework message class |
| U59 | Parent paths other than the empty path | Every sampled parent section holds an empty path, even for `vi.lib` parents, while the `Parent` item URL has the real one |
| U60 | Default data sizes for cluster, refnum and type definition fields in history entries | 17 of 31 classes; belongs to the deferred flattened-data pass |
| U61 | Whether implemented interfaces appear anywhere in the history | The one class with two `Parent` items had a single history parent |
| U62 | Whether a file saved for a previous version matches a native save by that version, apart from features the older version cannot represent | Not compared: every comparison so far is between LabVIEW 2026's Save for Previous and files labview-mcp's composer wrote for the same target, so its differences (recomputed compile results, extra compiled-code blocks, a dropped `VIVI`) describe the composer, not Save for Previous. Older LabVIEW recomputes compile results on load, so such differences would not stop it opening a file |
| U63 | The `instrState` bit 4 (0x10) seen on 9 of the 10 Save for Previous 15.0 files and the 19.0 file | Also set on 8 WireLint 24.0 files; no reference names it |
| U64 | Which differences labview-mcp saw between composed 15.0 files and LabVIEW's Save for Previous 15.0 files matter to a reader | Front-panel TypeID numbering and block-diagram `clumpNum`, `dsw`, `inplace` and `dIdx` differ; labview-mcp says LabVIEW recomputes them, so they are composer artifacts rather than Save for Previous properties |
| U65 | What the section indices of a `CPST` or `LPTH` block select when a menu has several | Not documented by pylabview or labview-mcp; the reader exposes the index and makes no claim |
| U66 | Whether the `CPST` and `LPTH` layouts hold for menus saved by LabVIEW releases other than the ones pylabview and labview-mcp examined | pylabview notes some LabVIEW 14 menus differ in version block and padding; no menu has been checked here |
| U67 | The other blocks of a menu (`PLM2`, `STR#`, `LST#`, `HLPP`, `HLPT`, `FLAG`, `PATH`, icons) | Not read; no layout is documented here |
| U68 | `.mnu` files whose type tag is not `LMNU` | The reader rejects them as unsupported; their format is unknown |
