# Repository instructions

These instructions apply to the standalone format-crate repository.

## Format research and reference repositories

Before researching or changing a format interpretation:

- Read the source and attribution notes in `THIRD_PARTY_NOTICES.md`, along
  with the related format definitions.
- Keep local clones of upstream reference projects in the untracked
  `.reference-repos/` directory at this repository root. Clone missing
  references there, and run `git pull --ff-only` in each existing clone before
  research so it uses current upstream sources.
- Search and read those local clones instead of repeatedly fetching the same
  source files over the network.
- Treat the clones as research aids only. Never use them as crate dependencies
  or vendor their code into this repository.
- Verify the specific license and retain required notices before adapting code
  or substantial text. Do not copy external binary fixtures into tests.
- Keep source claims distinct from project measurements and unverified
  interpretations in `THIRD_PARTY_NOTICES.md` and the format definitions.

## Keep format documentation aligned

When adding or changing format readers, writers, version conditions, field
interpretations, or supported file types, update the related definitions in
`docs/definitions/` in the same change. The interactive atlas covers binary
RSRC and native project, library, and class XML; it is not a second parser.

- Add or update structures, offsets or offset expressions, sizes, conditions,
  possible values, limitations, and source references affected by the change.
- Distinguish current reader behavior, observed fixture evidence, and verified
  historical applicability. Do not infer a release boundary or field meaning
  from missing evidence. Keep disputed interpretations and unsupported variants
  explicit.
- Reuse common layouts and XML vocabulary rather than copying definitions
  between related file types. Resource block types are peers in the RSRC
  directory; heap objects belong inside heap payloads.
- Follow the repository's format-research and attribution policy before
  consulting external references. Retain the relevant third-party notices.
- If an implementation area is not yet mapped by the atlas, document that
  coverage gap rather than presenting it as fully specified.

## Build and validate the atlas

Use Node.js 24 or later when updating the atlas; there are no npm dependencies.
Node is not required for normal Rust builds or viewing the generated page.
From the repository root:

```text
node --test docs/build.test.mjs
node docs/build.mjs
node docs/build.mjs --check
```

Edit viewer sources in `docs/web/`, including the authored `template.html`.
Regenerate locally whenever its definitions, viewer, or builder change; the
standalone output is written under the Git-ignored `target/` directory. It must
open directly with `file://`, without fetching data or loading external
scripts, fonts, or styles.

Check affected navigation, release comparisons, field values, and evidence in
a browser after viewer changes. Comparison is off by default.

See `docs/index.md` for the authoring structure and local generation steps.
