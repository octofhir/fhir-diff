# Changelog

## 0.1.0 — 2026-11-04

First release.

- Effective element trees: every profile merged over its whole base chain, down to the core
  type, through FHIR Schema; slices compared as elements (`Patient.identifier:mrn.system`).
- 31 rules in three severities (breaking, warning, info); `--fail-on` gate for CI.
- Text, Markdown, JSON and SARIF 2.1.0 reports.
- A base a package uses but does not list is taken from the other package's dependencies.
- Library without network or package store (`default-features = false`); `registry` and `cli`
  features.
