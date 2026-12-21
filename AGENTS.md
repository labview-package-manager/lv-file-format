# Repository instructions

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for development checks, format
research, attribution, and atlas maintenance.

Before starting any implementation, create a working branch from the latest
tip of `main`; do not implement directly on `main` or from a stale base.

When adding or changing the typed query views (`Rsrc::vi()`,
`XmlDocument::class()`, `XmlDocument::library()` and later ones), follow
[docs/query-api-guide.md](docs/query-api-guide.md).

Never run LabVIEW, or tools that drive it, from tests, examples, scripts or
agent sessions. Sample files come from the separate samples repository described
under "Sample corpus and LabVIEW" in [CONTRIBUTING.md](CONTRIBUTING.md); clone it
into `.reference-repos/lv-file-format-samples`, pull it before research, and use
it to check parsing doubts. Do not make tests or CI depend on it.

Before format research or interpretation changes, read
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the related format
definitions.
