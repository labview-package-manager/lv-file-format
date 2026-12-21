# Contributing

## Development setup

Install the stable Rust toolchain with [rustup](https://rustup.rs/), including
the `rustfmt` and `clippy` components. On Windows, the MSVC Rust target also
requires the Microsoft C++ build tools and a Windows SDK.

Node.js 24 or later is needed to build and validate the format atlas. It is not
needed for normal Rust builds or to view the generated page.

## Tests and fixtures

Add focused tests for new features and bug fixes. Tests should run from a clean
checkout without LabVIEW or ignored reference clones. Use synthetic binary data
for tests; do not copy external binary fixtures into the repository.

## Pre-commit checks

For Rust changes, run these commands from the repository root:

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --locked
```

Use targeted `cargo test <name>` runs while developing. CI runs formatting,
tests, and Clippy on Windows and Linux.

When atlas definitions, the viewer, or its builder change, run the
[atlas tests and generation checks](docs/index.md#authoring). After viewer
changes, also perform the [browser checks](docs/index.md#browser-checks).
For other documentation-only changes, check links and tables.

## Format research and attribution

Before researching or changing a format interpretation:

- Read [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the related
  [format definitions](docs/definitions/).
- Keep local clones of upstream reference projects in the untracked
  `.reference-repos/` directory at the repository root. Clone missing
  references there, and run `git pull --ff-only` in each existing clone before
  research so it uses current upstream sources.
- Search and read those local clones instead of repeatedly fetching the same
  source files over the network. The clones are research aids only; never use
  them as crate dependencies or vendor their code into this repository.
- Verify the specific license and retain required notices before adapting code
  or substantial text.
- Keep source claims distinct from project measurements and unverified
  interpretations in the notices and format definitions.
- To check definitions against saved files, run `cargo run --example survey --
  <directory>` over a corpus (for example WireLint's `tests/fixtures`). It only
  reads the files; record which corpus and LabVIEW version a result came from,
  and do not copy the files here. Open questions are tracked in
  [docs/research-register.md](docs/research-register.md).

## Sample corpus and LabVIEW

LabVIEW must never run in this repository's tests, examples, scripts or
pipelines, and agents must not start it or call tools that drive it. Doing so
may violate its license terms. Validation means decoding files that already
exist.

Project-created LabVIEW samples (for example one VI per setting, saved at
different LabVIEW versions) live in a separate repository and are produced by
hand, outside this repository, by someone licensed to do so:

- Clone that repository as `.reference-repos/lv-file-format-samples` (or point
  `LV_SAMPLES_DIR` at it) and run `git pull --ff-only` before research, as for
  the other reference clones. Never copy its files into this repository.
- Each sample is named for its case, such as `sample-non-reentrant.vi`, and has a
  manifest recording the case, the saved LabVIEW version, whether it was saved
  for a previous version or by that version, and how it was made.
- Use it to check doubts about parsing: run `cargo run --example survey --
  <samples directory>` or the other examples, compare each case with its
  baseline, and record the corpus, version and result in the research register
  or the atlas.
- `scripts/check-samples.sh` parses every file in the corpus and fails if one
  does not. It is for a local pre-commit hook only, not CI. It skips quietly when
  the corpus is absent. Install it from your own hook, for example by calling
  the script from a `pre-commit` hook; do not rely on it in CI or make a change
  depend on a corpus a clean checkout lacks.
- Unit tests still use synthetic data and must pass without the corpus.

## Format atlas

When adding or changing format readers, writers, version conditions, field
interpretations, or supported file types, update the related definitions in
[`docs/definitions/`](docs/definitions/) in the same change. The interactive
atlas covers binary RSRC and native project, library, and class XML; it is not
a second parser.

- Add or update affected structures, offsets or offset expressions, sizes,
  conditions, possible values, limitations, and source references.
- Distinguish current reader behavior, observed fixture evidence, and verified
  historical applicability. Do not infer a release boundary or field meaning
  from missing evidence. Keep disputed interpretations and unsupported
  variants explicit.
- Reuse common layouts and XML vocabulary across related file types. Resource
  block types are peers in the RSRC directory; heap objects belong inside heap
  payloads.
- Follow the format-research and attribution guidance above when consulting
  external references. Retain the relevant third-party notices.
- Document any implementation area not yet mapped by the atlas as a coverage
  gap.

Edit viewer sources in [`docs/web/`](docs/web/), including the authored
`template.html`. Regenerate the atlas locally when definitions, the viewer, or
the builder change. The standalone output is written under the Git-ignored
`target/` directory and must open directly with `file://`, without fetching
data or loading external scripts, fonts, or styles. Comparison is off by
default. See the [atlas authoring guide](docs/index.md#authoring) for details.

## Platform compatibility

Keep the crate compatible with Windows and Linux. Avoid assumptions about path
separators or filesystem behavior, and test platform-sensitive changes on both
systems when possible.

## Commit messages

Use Conventional Commits for commit subjects:

```text
<type>[optional scope]: <summary>
```
