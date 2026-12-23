# Extending the query API

This guide is for contributors and agents adding to the typed query layer
described in [decision 0001](decisions/0001-consumer-facing-query-api.md). Read
that decision first. This page says how to proceed; it does not repeat the
rationale.

## What exists

| Entry point | View | Groups |
|---|---|---|
| `Rsrc::vi()` | `Vi` | `metadata()`, `connector_pane()`, `diagram()` |
| `XmlDocument::class()` | `ClassView` | `metadata()`, `hierarchy()`, `members()`, `private_data()` |
| `XmlDocument::library()` | `LibraryView` | `metadata()`, `members()` |
| `Rsrc::menu()` | `MenuView` | `indices()`, `items(index)`, `paths(index)` |

Open: a `.lvproj` view, typedef-bound field labels in the class view, library
icons, `ParentClassLinkInfo` parents, and views over blocks the crate does not
read yet (`VITS`, `TM80`, `DFDS`, icons). The research register lists the
evidence gaps behind each.

## Shape of a view

- One constructor on the container (`Rsrc::x()` or `XmlDocument::x()`). It checks
  the file kind, resolves the saved version once, and returns a small `Copy`
  struct holding a reference to the document and that version. A kind mismatch is
  `Malformed` at construction, not later.
- Queries are grouped in small `Copy` structs returned by methods of the view
  (`metadata()`, `members()`), not added to the root type. Group by what a
  consumer asks, not by file layout.
- Every query reads lazily and never reparses the container. A malformed
  optional structure must not fail an unrelated query.
- Return types carry the distinction decision 0001 requires: `Ok(None)` or an
  empty list for an absent value or a feature that does not apply,
  `Error::Unsupported` for a layout the crate cannot read, `Error::Malformed`
  for bad data and `Error::Limit` for configured bounds. Never guess a value
  to avoid an error.
- Keep the low-level reader public. The view delegates to it instead of
  duplicating its logic, so callers who need raw access are unaffected.
- Document each method: purpose, `None` and error cases, and any choice the
  evidence does not settle (the library view says which scope wins when an item
  and its folder both carry one, and that this is unmeasured).

## Evidence before API

Expose an interpretation only when references agree or a measurement supports
it. Otherwise return raw bytes or an `Unsupported` error and record the open
point in [research-register.md](research-register.md). Follow the existing
examples: `Lvsr::reentrancy` follows a rule three sources agree on, while
`has_breakpoints` documents that it follows one source. Do not infer version
boundaries from missing evidence, and do not claim release support because a
file parses.

Editing or writing APIs need a separate decision. Establish evidence for the
operation, preserve untouched bytes and verify the result first (roadmap, work
item 5).

## Steps

1. **Research.** Read [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md), the
   related [definitions](definitions/) and the register. Use the local
   `.reference-repos/` clones, and add new findings, disagreements and unknowns
   to the register as you go.
2. **Reader.** Write or extend the low-level module with bounds and limits.
   Unit tests go in the module's own `#[cfg(test)]` block and use synthetic
   bytes or XML only.
3. **View.** Add the group and its queries on top of the reader. Test the view
   with synthetic input, including absent values, wrong property types and the
   wrong file kind.
4. **Validate on real files.** Run an example over a corpus, including the local
   samples repository when it is cloned (see CONTRIBUTING.md): `survey` for
   binary files, `hierarchy` for classes, `library` for libraries (add a small
   example for a new view). Record which corpus and LabVIEW version a result
   came from, and do not copy corpus files into this repository.
5. **Document.** Update the atlas definitions, the user-facing docs, the
   notices, the register and [index.md](index.md) in the same change, and add a
   short follow-up to decision 0001 for each new view.
6. **Check and commit.** Run the pre-commit commands in
   [CONTRIBUTING.md](../CONTRIBUTING.md). Use `feat:` for API changes and
   `docs:` for documentation-only changes.

## Avoid

- Adding queries to `Rsrc` or `XmlDocument` directly instead of to a view.
- Reading a version-dependent layout without using the resolved version.
- Resolving filesystem paths inside the crate; return the stored `URL` or path
  and let the caller resolve it, as the `hierarchy` example does.
- New dependencies unless needed; explain why when you add one.
- Splitting a module's tests into a separate file or a same-named directory.
