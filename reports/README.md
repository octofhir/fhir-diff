# US Core 6.1.0 → 9.0.0

The [profile report](us-core-6.1.0-to-9.0.0.md) and [SARIF output](us-core-6.1.0-to-9.0.0.sarif)
come from FHIR Diff 0.2.1 with separate package graphs for each side.
The reports cover specification changes. A single patient may encounter
several changes, or none.

| Scope | Compared | Potentially breaking | Warning | Info |
|---|---:|---:|---:|---:|
| Profiles and extensions | 70 | 67 | 254 | 88 |
| Root terminology, search and capability definitions | 159 | 1 | 82 | 343 |

Each severity column counts findings. The first column of numbers counts
definitions, matched by canonical URL within a resource type. Profile replacement
is a heuristic. See the report notes for the two transitive extension packages
skipped because US Core 9.0.0 pins `hl7.fhir.uv.extensions.r4@5.3.0` directly.
Use the declared version in the applicable guide when checking an individual
extension. No terminology provider was contacted to expand dynamic value sets.

## Reproduce

Use OctoFHIR CLI 0.1.1 with its bundled Canonical Manager 0.2.19 and an empty
package store. To build the exact CLI used here from source, download the
[verified revision](https://github.com/octofhir/fhir-toolbox/tree/606362ca86808b106cef8844431d4d4ff2d6447e)
and run `cargo install --locked --path cli` from its root with Rust 1.98 or later.
Check `octofhir --version` before comparing results.

Run these commands from this directory. The install commands retrieve
the published packages. Verify the isolated store against [fcm.lock](fcm.lock),
including exact versions, dependencies and archive integrity digests.

```sh
reference="$PWD/fcm.lock"
work=$(mktemp -d)
cd "$work" || exit 1
export FCM_PACKAGES_DIR="$PWD/packages" FCM_CACHE_DIR="$PWD/cache"
old=hl7.fhir.us.core@6.1.0
new=hl7.fhir.us.core@9.0.0
octofhir package install "$new"
octofhir package install "$old"
cp "$reference" fcm.lock
octofhir --offline package lock --check || exit 1
octofhir --offline diff "$old" "$new" --format markdown > comparison.md
octofhir --offline diff "$old" "$new" --format sarif > comparison.sarif
octofhir --offline diff "$old" "$new" --contracts --format json > contracts.json
octofhir --offline diff "$old" "$new" --contracts --format html > contracts.html
```

Keep the reference lock outside the installation directory until both installs
finish. A regular install can update an existing lock. The check compares the
completed store to the original graph. The reports remain in `$work`. The checked-in Markdown omits the final
blank line emitted by the CLI.

## What to investigate

- **Patient extensions.** The `Patient.extension:sex` slice references
  `us-core-individual-sex` in place of `us-core-sex`. Review mappings and
  compare the definitions before changing any stored extension.
- **REST API.** The earlier server CapabilityStatement advertised `Media`
  with an expectation of SHALL and search by `Patient.gender` with MAY.
  Both disappear in the new statement. Check actual servers and clients
  before removing a query or a resource from a production integration.
- **Data.** The minimum cardinality of `Patient.gender` drops from one to
  zero. In the [three synthetic patients](https://github.com/octofhir/fhir-toolbox/tree/606362ca86808b106cef8844431d4d4ff2d6447e/cli/examples/us-core),
  one becomes valid, one stays valid and one stays invalid. No record is
  unresolved in this small structural validation example. These counts do
  not estimate the effect on other datasets.
