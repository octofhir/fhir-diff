# Changelog

## 0.2.1

- Add `semantic::Catalog` and reports for CodeSystem, ValueSet, SearchParameter and
  CapabilityStatement. Folder and streaming ingestion work without the registry feature.
- Resolve pinned bases by StructureDefinition version. Missing pinned versions keep the
  dependency search open. The CLI uses independent pools, so a dependency from the proposed
  guide cannot fill a gap in the baseline. Review notes and refresh CI baselines.
- Compare inherited patterns, extension profiles, invariant expressions and ordered slices.
- Use Canonical Manager 0.2.19 for registry installation and dependency discovery.

## 0.2.0

### Migrating from 0.1

- Update `fhir-diff` to `0.2`. If you pass schemas into `Pool::effective` or
  use the `FhirVersion` returned by `model::release`, update your direct
  `octofhir-fhirschema` dependency to `0.4` in the same change. Rust treats
  the 0.3 and 0.4 types as distinct. Check `cargo tree -d` for duplicate
  schema versions after updating other consumers in the workspace.
- Use `default-features = false` for folder comparisons or host-provided
  packages. The optional `registry` feature enables SQLite and HTTP in
  Canonical Manager 0.2.17 so missing packages can be downloaded. The CLI
  includes this feature by default.
- Re-run your comparison before updating a CI baseline. The CLI exit codes
  are unchanged, but additional findings can now trigger `--fail-on`.

### Changes to reports

- Report tightened and relaxed limits inherited from package bases, including
  numeric, temporal and length bounds. Quantity comparisons require matching
  coded units. Decimal comparisons preserve JSON precision.
- Recognize invariant severity changes even when a constraint moves.
- Detect stricter slice ordering, open-at-end restrictions, new prohibited
  slices under open slicing, and changes to discriminator sets.

These findings describe changes to profiles. Determining which stored resources
fail the new constraints requires validation against the new profiles.

## 0.1.2 — 2026-11-06

- `profile-replaced`: the only profile of a type removed and the only one added are compared as
  a pair, so `us-core-implantable-device` → `us-core-device` shows what changed instead of a
  removal and an addition. `ProfileDiff::replaces` holds the old URL.
- `invariant-moved`: an invariant that moved to another element is one change. It is info when
  the expression says the same from there, `invariant-changed` otherwise.
- `elementdefinition-type-must-support` is read through octofhir-fhirschema 0.3.38: a new type
  slice is `must-support-added` only for a type that was not mustSupport before.
- US Core 6.1.0 → 9.0.0 report regenerated: 64 breaking changes.

## 0.1.1 — 2026-11-04

- Dependencies are read transitively and only while a base is still missing; value set and code
  system packages (`hl7.terminology.*`, VSAC, PHIN VADS) are never read for bases
  (`package::holds_no_profiles`, `base_dependencies`, `missing_bases`). US Core 6.1.0 → 9.0.0
  takes 7 s instead of 21 s in a debug build.
- Folders: only files that may be StructureDefinitions are parsed.
- US Core 6.1.0 → 9.0.0 report regenerated over SDC 3.0.0, the base 6.1.0 depends on: 66
  breaking changes.

## 0.1.0 — 2026-11-04

First release.

- Effective element trees: every profile merged over its whole base chain, down to the core
  type, through FHIR Schema; slices compared as elements (`Patient.identifier:mrn.system`).
- 31 rules in three severities (breaking, warning, info); `--fail-on` gate for CI.
- Text, Markdown, JSON and SARIF 2.1.0 reports.
- A base a package uses but does not list is taken from the other package's dependencies.
- Library without network or package store (`default-features = false`); `registry` and `cli`
  features.
