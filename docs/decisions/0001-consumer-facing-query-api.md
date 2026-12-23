# Decision 0001: Consumer-facing query API

- Status: Accepted
- Date: 2026-12-21

## Context

The crate provides low-level readers and writers for LabVIEW file structures.
Some helpers infer the saved LabVIEW version from an RSRC file, while other
format-specific APIs require callers to pass `Version` explicitly. The current
API does not provide one consistent way for a consumer to ask for a
format-level fact and distinguish an absent value from a layout or version the
crate cannot interpret.

Adding every convenience method directly to `Rsrc` would make it a catch-all.
A generic request/feature enum would avoid that method growth but weaken
discoverability and compile-time typing. Re-parsing the whole file per request
would also be unnecessary.

## Decision

Evolve toward a typed, consumer-facing query layer organized by file kind and
domain, while retaining the existing low-level APIs for callers that need
direct access to format primitives.

The higher-level layer should:

- Group related queries behind a small number of cohesive views rather than
  adding every query to the root container type.
- Resolve the saved LabVIEW version when creating or using a view, and reuse
  it for version-dependent queries. It must not reparse the whole container
  for each request.
- Parse requested structures lazily; a query should not fail because an
  unrelated optional structure is malformed or unsupported.
- Return typed values and use the crate's `Result` errors to distinguish
  malformed data, limits, and unsupported or unverified layouts. An absent
  value or a feature that does not apply to the file should be represented
  separately from an unsupported layout.
- Avoid claiming support for a release merely because a file parses or a
  version branch exists. Support remains specific to the format feature and
  evidence available for it.

The first implementation slice is an immutable `Rsrc::vi()` view with
`metadata()`, `connector_pane()`, and `diagram()` groups. It resolves and
retains the `LVSR` save record and version when the view is created, while
loading each requested structure only when its query is called. XML documents
and additional query groups remain open for follow-up. Editable representations
must not expose stale version-dependent results after the saved version record
changes.

## Illustrative API sketch

This is an example of the intended shape, not an API committed by this
decision:

```rust
let file = Rsrc::parse(&bytes)?;
let vi = file.vi()?;

let description = vi.metadata().description()?;
let pattern = vi.connector_pane().pattern()?;
let graph = vi.diagram().graph()?;
```

Queries would keep absence distinct from unsupported layouts. For example, a
connector-pane query could return `Ok(None)` when the VI has no pane, while an
unsupported or unverified layout would return `Error::Unsupported`. Malformed
data and configured size limits would remain separate errors.

## Consequences

- Common consumers can use a stable, typed entry point without managing
  version plumbing for every query.
- Low-level parsing remains available and does not need to be removed or
  hidden.
- New query groups require explicit support and error semantics; the facade
  does not imply complete LabVIEW-version coverage.
- Implementation should be incremental, adding views around demonstrated
  consumer workflows rather than creating a broad abstraction in advance.

## Follow-up: class view

`XmlDocument::class()` adds the first XML slice. It returns an immutable
`ClassView` that resolves the saved version once and groups lazy queries as
`metadata()`, `hierarchy()`, `members()` and `private_data()`. Absent
properties are `None`; layouts the crate cannot read, such as a history whose
fields are not plain scalars, are `Unsupported`, while `hierarchy().current_parent()`
keeps working for those classes. Library and project views remain open. The
view reads the XML tree only; resolving parent `URL`s to files stays with the
caller, as the hierarchy example shows.

`XmlDocument::library()` adds the matching `LibraryView` with `metadata()` and
`members()`. Members include folders, the folder-inherited scope of each item
(its own `NI.LibItem.Scope`, else the nearest folder's, else public) and the
Friends List. Which scope wins when an item and its folder both carry one is
unmeasured; the view applies the item's own value and says so. Project views
remain open.

## Follow-up: menu view

`Rsrc::menu()` adds a binary view for palette menus (`.mnu`, file type `LMNU`)
instead of widening `Vi`. A menu has no `LVSR`, so it has no saved version, and
`FileType::Menu` is not a VI (`is_vi()` is false). The view lists the section
indices of the `CPST` and `LPTH` blocks (`indices()`) and reads the item names
(`items(index)`) and container paths (`paths(index)`) of a section. Only what
pylabview and labview-mcp document is read; the other blocks and the meaning of
the indices are open in the research register (U65 to U68). A resource with a
different type tag is `Unsupported`. Malformed records are `Malformed`, not
guessed.
