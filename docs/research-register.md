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
| D1 | `LVSR` `viFlags2` bit 2 | pylabview names it `SystemVI`; pylavi uses it as "save for previous" | Atlas marks the bit disputed; no accessor | Save the same VI with and without "Save for Previous Version" and diff the word; check a system VI such as one in `vi.lib` |
| D2 | Breakpoints | pylavi: `instrState` bit 29 is "breakpoints set", bit 30 also counts as debuggable, and offset 116 is a breakpoint count. pylabview and labview-mcp: breakpoint-like state is `execFlags` bit 12 meaning "suspend when called" | Crate keeps `has_breakpoints` (bit 29, single source) and adds `suspend_when_called` (bit 12, measured) | Save VIs with a real breakpoint, with suspend-when-called, and with neither; compare bits 29, 30, offset 116 and `execFlags` bit 12 |
| D3 | Reentrancy bit names | pylavi calls `execFlags` bit 24 "reentrant" and bit 5 "preallocate"; pylabview and labview-mcp call bit 5 `IsReentrant` and bit 24 `SaveParallel` | Same masks, so the decoded combination agrees; atlas uses the measured meaning | Confirm the combination table for bit 24 set with bit 5 clear, which no source measured |
| D4 | `execPrio` range | pylabview expects 0..4; labview-mcp measured 5 for subroutine with `execFlags` bit 17 | Atlas lists 0, 1 and 5 | Measure values 2, 3 and 4 against the VI Server priority names |
| D5 | Type code 0x33 | pylabview names it Picture; this crate reads its defaults as length plus bytes alongside 0x30 | Atlas notes both | Find a LabVIEW-saved picture control and compare its descriptor and default data |
| D6 | `PTH0` kind 3 | The crate maps it to UNC by analogy with the `unc ` tag. pylabview says kinds can be 0..3 but has seen only 0 and 1; lvpm treats values above 2 as unknown | Atlas labels it "crate mapping only" | Find or create a `PTH0` with kind 3 (a UNC path) and read its record |
| D7 | Heap block by release | pylabview comments associate `BDHP` with LabVIEW 5 to 7 beta, `BDHb` with 7 and 8, and `BDHc` with 10 to 12. labview-mcp and this crate handle current LabVIEW files that carry `FPHb` and `BDHb` | Atlas does not assert a release range for any heap variant | Survey which heap blocks files saved by 7, 8.6, 2010, 2014 and 2020+ contain |
| D8 | lvpm `PTH0` encoder comment | Its comment says a `u32` component count, while its decoder reads a `u16` kind and a `u16` count; the bytes agree for kind 0 | None needed | None; recorded only so the comment is not copied |

## Unknown or unverified

### `LVSR`

| ID | Question | Sources | Notes |
|---|---|---|---|
| U1 | Meaning of `field0C` (all bits except 2), `flags10`, `execState`, `field28`/`field2C`/`field30`, `field4C`, `field50_md5`, `field70`, `field78_md5` | pylabview names the widths only | Diff VIs differing in one setting at a time; check whether `execState` equals the live VI Server property |
| U2 | Inputs of `libpass_md5`, `field50_md5`, `field78_md5` and `viSignature` | pylabview calls them MD5 or hash; no formula | Compare against the `BDPW` hash inputs; vary the library password |
| U3 | Polarity of `buttonsHidden` and of `frontpFlags` bit 7 | pylabview describes display settings, but names the first "hidden" | Toggle the toolbar button settings and diff |
| U4 | `execPrio` values 2 to 4, `prefExecSyst` values 1, 2 and 4, `inlineStg` value 0 | labview-mcp measured only some values | Measure each dialog choice |
| U5 | Release boundaries for each `LVSR` field group (7.0, 8.0, 10.0 release, 14.0, 15.0) and the 120-byte size | pylabview code gates and size comments, not measurements | Needs LabVIEW-saved fixtures around each boundary; the roadmap already requires them |
| U6 | The crate reads `inlineStg` by payload length, not by saved version | Crate behavior | Decide whether to gate by version once U5 is settled |

### `BDPW` and heaps

| ID | Question | Notes |
|---|---|---|
| U7 | First build that stores `hash_2` | Absent in 7.1 and present in 8.6 beta 7 per pylabview; `>= 8.0` is its code condition |
| U8 | Content grammar of `FPHP` and `BDHP` | No reference documents it; `FPHc` and `BDHc` parsing is a TODO in pylabview and the crate only hashes their content |
| U9 | Other heap identifiers pylabview lists: `FPHT`, `FPHX`, `FPHB` | Not handled by the crate; nothing says if files exist |
| U10 | Whether LabVIEW diagnostics naming "BDHP" for `BDHb` files reflect an internal heap name only | Inferred from labview-mcp crash notes and link-list identifiers |
| U26 | Meaning of most of the ~800 field tags and 385 classes in `docs/heap-tags.md` | Names only; no value layouts. The same field number can name different fields under different classes, and pylabview's class-specific lists cover only some classes |
| U27 | Whether tag and class numbering is stable across releases | pylabview's lists accumulate names across versions without recording when each appeared |
| U11 | `VITS` layout | labview-mcp reports a second copy of a type definition inside `VITS` with mixed `u16` and `u8` length prefixes and says pylabview fails to parse it on nearly every file |

### Type descriptors

| ID | Question | Notes |
|---|---|---|
| U12 | Refnum bodies for each reference kind | Only the `u16` kind is mapped |
| U13 | Descriptor flag bits 0 to 5 and 7; main types 8 and 0xF | pylabview marks them unknown |
| U14 | Bodies for tag, measure data, fixed-point, external data, block variants and `String2` (0x31) | Exist in pylabview classes; not summarised in the atlas |
| U15 | Version gates in pylabview (8.0 development stage, 8.0 beta, 8.2 beta, 8.0 release stage, 10.0 alpha) | Code conditions; their stage arguments were read from `isGreaterOrEqVersion` |
| U16 | Type-map flags in `TM80` | pylabview lists names with several guesses; not in the atlas |
| U17 | Label location | Heuristic search of the last 256 bytes in both pylabview and this crate; no schema |

### Paths and links

| ID | Question | Notes |
|---|---|---|
| U18 | Where `PTH1` and `PTH2` appear, and how they differ | pylabview parses them with one class and no reference separates them |
| U19 | Text encoding of component bytes | pylabview uses the VI's text encoding setting |
| U20 | Whether empty components mid-path mean anything | labview-mcp measured leading ones only |
| U21 | Complete list of symbolic roots (`<vilib>`, `<userlib>`, `<instrlib>`, others) | lvpm maps three and keeps the rest as other |
| U22 | Tails of the 111 link kinds this crate does not decode | pylabview has no reader for 65 of its 113 kinds and only partial readers for some of the rest; preserved only in tolerant mode |
| U24 | Meaning of the VI link reference group fields other than the library version | pylabview leaves them as unnamed fields A, 4, B, C and D |
| U25 | Whether pylabview's link version gates match the crate's (8.5 and 8.6 flag width, 14.0 packed flag byte, 12.0 typed flag word, 8.2 offset list) | The crate matches the first two; the others are not checked |

### Sources

| ID | Question | Notes |
|---|---|---|
| U23 | lvkit was not available locally for this pass | Its free-label versus owned-label claim stays unreviewed |
