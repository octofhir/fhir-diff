<p align="center"><img src=".github/banner.png" alt="octo/diff — FHIR profiles compared, breaking changes caught in CI" width="100%"></p>

<p align="center"><b>Semantic diff of FHIR packages and profiles, with a breaking-change gate for CI.</b></p>

<p align="center">
  <a href="https://github.com/octofhir/fhir-diff/actions/workflows/ci.yml"><img src="https://github.com/octofhir/fhir-diff/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License: MIT OR Apache-2.0"></a>
</p>

```sh
fhir-diff hl7.fhir.us.core@6.1.0 hl7.fhir.us.core@9.0.0
fhir-diff ./old-ig/output ./new-ig/output --fail-on breaking --format sarif -o fhir-diff.sarif
```

The arguments are either `name@version`, fetched from the FHIR package registry into the local
package store along with the package's dependencies, or a folder holding an unpacked package (a
`package/` subfolder or the files directly).

The [US Core 6.1.0 → 9.0.0 report](reports/us-core-6.1.0-to-9.0.0.md) compares
70 profiles and extensions. It identifies 67 potentially breaking changes across
the guide. See the [pinned inputs, limitations and dataset example](reports/README.md)
before applying this gate to an upgrade.

## How it works

1. Every StructureDefinition of both packages is converted to
   [FHIR Schema](https://github.com/octofhir/fhirschema-rs).
2. Each profile is merged over its whole base chain, down to the core type, into an
   **effective element tree**. A change inherited from a base profile counts as much as one the
   profile makes itself. The diff never trusts a differential on its own.
3. The two trees of each profile (matched by canonical URL) are compared element by element,
   slices included (`Patient.identifier:mrn.system`).
4. Every change is given a rule and a severity.

Choice elements are compared as one element whatever form the profile uses to narrow them.
`effective[x]` restricted to `dateTime` and a constraint on `effectiveDateTime` compare equal.

Reference targets that move from a core type to a profile of the same type
(`Practitioner` → `us-core-practitioner`) are reported once as `target-narrowed`.

A package never says that one profile replaces another. When the only profile of a type that
disappeared meets the only one of that type that appeared, the two are compared as a pair and
reported as `profile-replaced`, so the changes between them show. Extensions are never paired.

An invariant that left one element and arrived on another is reported once, as `invariant-moved`
when its expression says the same from the new element, as `invariant-changed` otherwise.

`mustSupport` on a choice covers the types marked with `elementdefinition-type-must-support`, or
all of them if none is marked.

## Rules

| Severity | Rules |
|---|---|
| **breaking**: an instance valid against the old profile may be invalid against the new one, or implementers gain an obligation | `profile-removed`, `profile-replaced`, `min-increased` (including a new required slice), `max-decreased`, `bound-tightened`, `type-removed`, `target-removed`, `must-support-added`, `binding-stronger` (to extensible or required), `binding-added` (required or extensible), `invariant-added` (error), `invariant-promoted` (warning → error), `fixed-added`, `fixed-changed`, `pattern-tightened`, `extension-profile-changed`, `slice-order-changed`, `slicing-closed`, `slicing-ordered`, `slicing-open-at-end` (unmatched entries must come last) |
| **warning**: may break, depending on content the diff does not see | `value-set-changed` (under a required or extensible binding), `invariant-changed`, `invariant-warning-added`, `target-narrowed`, `base-changed`, `slice-removed`, `slicing-discriminator-changed`, `modifier-changed`, `extension-version-changed` |
| **info**: relaxations and additions | `profile-added`, `min-decreased`, `max-increased`, `bound-relaxed`, `type-added`, `target-added`, `must-support-removed`, `binding-stronger-advisory` (example → preferred), `binding-weaker`, `invariant-moved`, `invariant-removed`, `invariant-demoted` (error → warning), `fixed-removed`, `slicing-opened`, `slicing-unordered`, `slice-added`, `pattern-relaxed`, `extension-profile-removed`, `extension-profile-relaxed` |

A shorter `maxLength`, a higher `minValueInteger` or a lower `maxValueInteger`
can invalidate existing data even when cardinality stays the same.
The diff compares explicit limits by element ID across the profile and its
available package bases. It covers `maxLength`, `date`, `time`, `dateTime`, `instant`
and numeric bounds
(`integer`, `integer64`, `positiveInt`, `unsignedInt`, `decimal`). Decimal bounds
are compared by numeric value with the precision of the JSON input, so
`1.0` and `1.00` are equivalent. Time comparisons retain fractional seconds.
Overlapping partial dates such as `2024` and `2024-05` have no definite order,
so the diff skips that comparison. Timestamps compare in UTC across offsets
while reports keep the original values. A date-only `dateTime` is compared
only with another date-only value.

For `minValueQuantity` and `maxValueQuantity`, the diff requires a numeric
value, an explicit `system` and `code`, and no comparator. It compares
values only when both coded units match exactly. For example, changing
a maximum from 10 mg to 9 mg is breaking. A change from 10 mg to 0.009 g
is skipped because the diff does not convert units. The display label
(`unit`) does not affect the comparison.

A new `0..0` slice can reject data that previously matched no named slice.
Under open or open-at-end slicing, the report marks this as `max-decreased`
and flags removal of the prohibition as `max-increased`. Closed slicing
already excludes unmatched entries.

Changing the type or path of a discriminator can assign existing entries to
different slices. The report warns when the set of discriminators changes.
Reordering the same discriminators produces no warning.

## Options

| Option | |
|---|---|
| `--format text\|markdown\|json\|sarif` | Text for a terminal or CI log (the default), Markdown for people, JSON for tools, SARIF 2.1.0 for code scanning |
| `--min-severity info\|warning\|breaking` | Report only changes at least this severe |
| `--fail-on never\|warning\|breaking` | Exit 1 when a change at least this severe is found (exit 2 on errors) |
| `--profile URL\|NAME` | Compare only these profiles (repeatable) |
| `-o FILE` | Write the report to a file |

### GitHub Actions

```yaml
- run: fhir-diff hl7.fhir.us.core@9.0.0 ./output --fail-on breaking --format sarif -o fhir-diff.sarif
- uses: github/codeql-action/upload-sarif@v3
  if: always()
  with:
    sarif_file: fhir-diff.sarif
```

SARIF results point at `package/StructureDefinition-*.json`. Their logical location is
`<profile url>#<element path>`.

## Accuracy

`cargo run --example selfcheck -- <package>` compares each effective tree with the snapshot
the package publishes, on min, max and mustSupport of every element:

| Package | Elements | Agree |
|---|---:|---:|
| `hl7.fhir.us.core@9.0.0` | 2,455 | 99.4% |
| `hl7.fhir.us.core@6.1.0` | 2,133 | 99.3% |

Known gaps:

- Bases are looked for in the package's dependencies, transitively, while one is still missing;
  value set and code system packages (`hl7.terminology.*`, VSAC, PHIN VADS) are never read. When
  a base is unavailable or ambiguous, review the report notes before acting on the comparison.
  Each CLI input has an independent pool. Library callers can explicitly opt in to borrowing
  missing bases with `Pool::pair` for exploratory comparisons.
- mustSupport set on a choice through a type slice (`value[x]:valueCodeableConcept`) shows on
  the slice, not on the choice.
- Profile comparisons flag changes to required bindings. Compare the root packages separately
  with `semantic::diff` to inspect the underlying definitions. No expansion service is called.

## Library

```toml
[dependencies]
fhir-diff = { version = "0.2", default-features = false }
```

When upgrading from 0.1, [align the FHIRSchema types and review new CI findings](CHANGELOG.md#020).

Without default features, the crate reads packages from folders or from definitions you hand it
(`Loaded`). This configuration omits the registry client and SQLite package store.

- `registry`: `load("name@version")` installs from the FHIR package registry into the local
  package store (octofhir-canonical-manager).
- `cli` (default): the `fhir-diff` command; enables `registry`.

```rust
let (old, new) = (fhir_diff::load("./old")?, fhir_diff::load("./new")?);
let (old_pool, new_pool) = (fhir_diff::Pool::new(&old), fhir_diff::Pool::new(&new));
let report = fhir_diff::diff("old", &old_pool, "new", &new_pool, &Default::default());
println!("{}", fhir_diff::report::text(&report, fhir_diff::Severity::Info));
```

## Terminology and integration contracts

```rust
use fhir_diff::semantic::{diff, read_folder};
use std::path::Path;
let before = read_folder(Path::new("./old"))?;
let after = read_folder(Path::new("./new"))?;
let contracts = diff("old", &before, "new", &after);
println!("{}", serde_json::to_string_pretty(&contracts)?);
```

Use one `semantic::Catalog` per root package. For a database or archive, call
`catalog.ingest(&resource)` with each JSON definition. Duplicate canonicals within one
resource type and package are errors. Check notes for missing URLs or incomplete context.

- **CodeSystem** compares nested concepts, hierarchy, display, status and content policies.
  Check removed complete-system codes against stored codings and mapping tables.
- **ValueSet** compares explicit inclusion and exclusion sets. Review imports, filters and
  whole-system changes with a pinned terminology provider. Generated expansions are ignored.
- **SearchParameter** compares codes, types, bases, targets, expressions and search options.
  Replay queries that use changed parameters before switching endpoints.
- **CapabilityStatement** compares client and server REST contracts separately. Review lost
  interactions, searches and operations with the integration owner.

These are potential compatibility risks. To assess actual data locally, run
[OctoFHIR impact](https://github.com/octofhir/fhir-toolbox/tree/main/cli) with the two pinned
guides and a representative dataset. Resolve missing profiles before interpreting the totals.

## Install

```sh
cargo install --locked fhir-diff --version 0.2.1
```

## Building

```sh
cargo build --release
cargo test
```

## License

MIT OR Apache-2.0.
