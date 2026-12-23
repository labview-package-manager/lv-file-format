# LabVIEW Format Atlas

The atlas is interactive documentation of selected LabVIEW file-format
structures. It does not load or parse user files. Binary RSRC and native XML
have separate views, with shared definitions and file-type specializations.
Its initial coverage is intentionally partial.

See the [format crate roadmap](roadmap.md) for proposed version-compatibility
work.

Generate `target/format-atlas/index.html` with `node docs/build.mjs` from the
repository root. The output is ignored by Git so it cannot be committed
accidentally. Everything needed for navigation, diagrams, examples, and
comparisons is embedded in that file. No web server, LabVIEW installation, or
npm packages are needed. Source-reference links lead to GitHub and need a
network connection.

Open the generated file locally; the atlas is not published to GitHub Pages.

## Implementation coverage

The atlas documents selected contracts of the current crate implementation.
It is not a complete specification of every file accepted by LabVIEW.

| Area | Documented coverage | Remaining limits |
|---|---|---|
| RSRC container | Header, block and section directory entries, coding, validation and writing/preservation notes | Not every information-region field is mapped |
| `LVSR`, `BDPW`, `STRG` | Full `LVSR` field map from pylabview with flag bits cross-checked against pylavi and labview-mcp, hash chunks, optional hash verification/refresh notes and description strings | Most `LVSR` fields beyond the crate's selected ones are reference-derived, not decoded or fixture-verified; several bit meanings are single-source or disputed; the pre-4.0 string-list reader branch is described but not drawn |
| `CONP`, `DTHP`, `VCTP` | Connector reference, heap type slice, flat pool and top-level table | Selected descriptor bodies only |
| Type Descriptor | Shared entry header, the pylabview type-code catalog, reference-derived body layouts, array/cluster and Function notes | Body layouts and version gates are reference-derived and not fixture-checked; refnum bodies are not mapped; label extraction is heuristic |
| `LIvi`, `LIbd`, `LIfp`, `LIds` | Shared list grammar, object header, version branches, `VILB` and `IUVI` tail notes | Other tails are preserved only in tolerant mode, not semantically decoded |
| `PTH0`, `PTH1`, `PTH2` | Embedded path envelopes, kinds, components and writing contracts | Text encoding and historical applicability are not asserted |
| `FPHb`, `BDHb` | Shared node grammar, selected classes/tags and extracted values | No complete per-class member layouts |
| `FPHP`, `BDHP` | Length-prefixed uncoded envelope | Heap content grammar is not documented |
| `FPHc`, `BDHc` | Format-3 envelope, data block, uid, rectangle and type chains (lvkit) | Not decoded by the crate except for the `BDPW` hash; release range disputed |
| `TM80`, `DFDS`, `PICC`, `DSIM` | Type map flags, the default-data walk rule and where values live by release, decoration points and embedded pictures | Data fill layouts, most flag bits and the DSIM preamble are undocumented; the crate reads none of these blocks |
| `ICON`, `icl4`, `icl8` | Icon sizes, pixel order and palettes, plus the `NI.Lib.Icon` XML payload | Other icon blocks and layer data are not covered; palette readers disagree |
| `CPST`, `LPTH` | The `.mnu` palette file type and its item list and container paths (pylabview, labview-mcp) | Not checked against saved files; the other blocks of a menu are not read |
| `VITS`, `TRec` | Saved tags and text-record layouts (lvkit) | Reference-derived only; not read by the crate |
| Control defaults | Type-resolution chain, flattened strings, array/cluster traversal and failure handling | Unsupported type kinds remain explicit per-control errors |
| Diagram graph | Identity, saved multi-endpoint nets, retained fields, topology issues and limits | No execution or dataflow semantics |
| Native XML | Project/library/class roots, selected scoped properties, member URLs, reader contracts, and labview-mcp's measured item types, scope, inheritance and build-specification conventions, and the Bin property envelope, class private data control and mutation history layout and class parents (read by `ClassHistory`) | No complete schema, embedded payload decoder or historical schema comparison; the project rules were not checked against a project file here |

Disagreements between references and open questions are tracked in the
[format research register](research-register.md). Class identifiers, field tags
and node-grammar details from pylabview are listed in the
[heap tag reference](heap-tags.md).

The **LabVIEW release context** selector uses application releases, not RSRC
container format numbers. Its entries are reference contexts, not a list of
versions the crate supports. Most diagrams describe current reader behavior;
their coverage notes state whether historical applicability is known. A
version-dependent branch in the source is distinct from a layout verified
against a saved file of that release.

In particular, the binary reference includes historical `LVSR` sizes for
6.0.1, 7.1, 10.0 release and 14.0 (the 120-byte 8.0 to 10.0 beta and 144-byte
15.0 sizes are noted in text only), and a 24.0 context built from a read-only survey of 53 WireLint fixtures
(see the [research register](research-register.md)); that corpus is the only
binary snapshot and was not independently saved for format research. The XML reference includes selected library/class fixtures carrying
`LVVersion="24008000"` (24.0 release); it is not a complete 24.0 XML schema.

Contributors extending the typed query API should follow the
[query API guide](query-api-guide.md).

## Authoring

Keep format knowledge separate from presentation:

| Location | Purpose |
|---|---|
| [definitions/catalog.json](definitions/catalog.json) | Format families, file-type groups, release contexts, and shared descriptions |
| [definitions/binary.json](definitions/binary.json) | RSRC header, peer resource blocks, shared heap grammar, fields, sizes, conditions, and evidence |
| [definitions/xml.json](definitions/xml.json) | Shared XML vocabulary, type-specific roots and properties, release evidence, and annotated examples |
| [web/template.html](web/template.html) | Authored viewer template; not a standalone page |
| [web/viewer.js](web/viewer.js) | Navigation and rendering; no format parser |
| [web/styles.css](web/styles.css) | Offline, responsive presentation using system fonts |
| [build.mjs](build.mjs) | Standard-library-only validator and deterministic bundler |
| [build.test.mjs](build.test.mjs) | Focused validation and bundling tests |
| `target/format-atlas/index.html` | Locally generated, Git-ignored standalone page |

The build combines the definitions, HTML template, JavaScript, and CSS into
the single standalone page under `target/format-atlas/`. Do not edit the
generated output or open the template directly.

Node.js 24 or later is needed only when generating or validating the atlas, not
for normal Rust builds or viewing the page. Run from the repository root:

```text
node --test docs/build.test.mjs
node docs/build.mjs
node docs/build.mjs --check
```

The same commands work on Windows and Linux. The build emits no timestamps
or machine-specific paths. It normalizes line endings to LF and embeds JSON
as inert, escaped data. The check command fails if the local output is missing
or stale.

Edit a definition and regenerate locally. Do not commit the generated output.
The [contributor guide](../CONTRIBUTING.md) requires related atlas updates when
format code changes.

### Definition conventions

| Property | Contract |
|---|---|
| `id` | Stable, unique identifier within its collection |
| `sources` | Repository-root-relative paths, checked for existence; attribution remains in the [notices](../THIRD_PARTY_NOTICES.md) |
| `coverage` | What is implemented, observed, or unverified; never infer historical applicability |
| `fields` / `layout` | Either inline fields or a named reusable binary layout, not both |
| `offset` | Nonnegative byte offset, or an expression for variable-length structures |
| `size` / `sizeByRelease` | Fixed/symbolic size, or an explicit size for every selectable binary release |
| `since` | Inclusive minimum LabVIEW major version for a binary field, only where supported by evidence |
| `values` | Pairs of example/known values and meanings; an empty list means no domain is documented |
| `valueNote` | Whether examples are illustrative, partial, combinable flags, or unknown |
| `opaque` | Region or payload whose internals are not described here, not necessarily unknown elsewhere |
| `kind` | `header` for container/directory records; `block` or `heap` for peer RSRC block types; `record` for embedded payload records, which are not listed as resource blocks |
| `bits` | Selected flag positions and meanings; disputed meanings retain their caveats |
| `guide` | Expandable decoding, validation and writing notes for any structure; heap variants without a guide show an explicit gap |
| `releaseEvidence` | Explicit XML context evidence; missing entries show a gap, not the nearest schema |

XML shared definitions use `{root}`, `{descriptionKey}`, and `{id}`
placeholders. Kind-specific fields extend that vocabulary. XML examples link
each line to a field ID; the validator rejects broken links and unknown
placeholders.

The initial binary view groups `.vi`, `.vim`, and `.vit`, with `.ctl` separate.
RSRC block types are peers, not children of a heap category. Heap objects,
scopes, and tags are documented inside heap payloads. Version-b grammar is
not substituted for unmapped `FPHP` or `BDHP` variants.

The atlas is not a second executable parser. Its validator catches missing
data, stale output, and broken references, but cannot prove that a format
claim is correct. Check definitions against code and fixtures, distinguish
reader contracts from a complete specification, and retain conflicting
evidence. Follow [decision 0001](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0001-project-identity-and-format-references.md)
and [decision 0050](https://github.com/felipefoz/wire-lint/blob/main/docs/decisions/0050-shared-labview-format-crate.md)
before new external format research.

## Browser checks

After viewer changes, open the generated page directly using a `file://` URL.
Check both families, file-type navigation, field selection, value examples,
release comparisons, evidence, the default no-comparison state,
comparison-only fields, explicit knowledge gaps, heap disclosure, and
narrow-screen layout. The authored template in
`web/` is not a standalone page; it must be bundled first.

## Local generation

The atlas has no GitHub Actions workflow or Pages deployment. Generate and
validate it locally with the Node.js commands above. Its generated output is
Git-ignored.
