//! Package-local contract changes, independent of the StructureDefinition pool.
//!
//! Ingest one root package per side. Membership changes describe a published
//! definition, not a validation result for any particular FHIR resource.
mod contracts;
mod terminology;

use crate::{Change, Severity, Status};
use Severity::{Breaking, Info, Warning};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Resource types to select when streaming the root package from a store.
pub const RESOURCE_TYPES: [&str; 4] = [
    "CodeSystem",
    "ValueSet",
    "SearchParameter",
    "CapabilityStatement",
];

type Set = BTreeSet<String>;
type Fields = BTreeMap<&'static str, String>;

#[derive(Debug)]
struct Entry {
    publication_status: Option<String>,
    version: Option<String>,
    body: Body,
}

#[derive(Debug)]
enum Body {
    Codes(terminology::Codes),
    Values(terminology::Values),
    Search(contracts::Search),
    Capability(contracts::Capability),
}

/// Only selected semantic fields of canonical resources from a single package.
/// No dependency traversal, terminology service or expansion is consulted.
#[derive(Debug, Default)]
pub struct Catalog {
    entries: BTreeMap<(String, String), Entry>,
    missing: BTreeMap<String, usize>,
}

impl Catalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns false for unrelated resources and entries without a canonical URL.
    /// Multiple definitions of the same type and URL on one side are ambiguous,
    /// even when their business versions happen to be equal.
    pub fn ingest(&mut self, resource: &Value) -> Result<bool, String> {
        let kind = text(resource, "resourceType");
        if !RESOURCE_TYPES.contains(&kind) {
            return Ok(false);
        }
        let url = text(resource, "url");
        if url.is_empty() {
            *self.missing.entry(kind.into()).or_default() += 1;
            return Ok(false);
        }
        let key = (kind.to_owned(), url.to_owned());
        let version = string(resource, "version");
        if let Some(other) = self.entries.get(&key) {
            return Err(format!(
                "ambiguous {kind} {url}: versions {} and {} in one package",
                other.version.as_deref().unwrap_or("(unspecified)"),
                version.as_deref().unwrap_or("(unspecified)")
            ));
        }
        let body = match kind {
            "CodeSystem" => Body::Codes(terminology::Codes::read(resource)?),
            "ValueSet" => Body::Values(terminology::Values::read(resource)),
            "SearchParameter" => Body::Search(contracts::Search::read(resource)),
            "CapabilityStatement" => Body::Capability(contracts::Capability::read(resource)?),
            _ => unreachable!(),
        };
        self.entries.insert(
            key,
            Entry {
                version,
                publication_status: string(resource, "status"),
                body,
            },
        );
        Ok(true)
    }
}

/// Read an unpacked package or its inner package directory, one JSON file at
/// a time. Skip hidden indexes and nested example folders.
pub fn read_folder(path: &Path) -> Result<Catalog, String> {
    let inner = path.join("package");
    let dir = if inner.is_dir() {
        inner.as_path()
    } else {
        path
    };
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let file = entry.path();
        if file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            && !entry.file_name().to_string_lossy().starts_with('.')
            && entry.file_name() != "package.json"
            && file.is_file()
        {
            paths.push(file);
        }
    }
    paths.sort();
    let mut catalog = Catalog::new();
    for file in paths {
        let at = |e: String| format!("{}: {e}", file.display());
        let bytes = std::fs::read(&file).map_err(|e| at(e.to_string()))?;
        let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
        if bytes.iter().find(|c| !c.is_ascii_whitespace()) != Some(&b'{') {
            continue;
        }
        // Skip snapshots, Bundles and examples before allocating a JSON tree.
        #[derive(serde::Deserialize)]
        struct Header {
            #[serde(rename = "resourceType", default)]
            kind: String,
        }
        let header: Header = serde_json::from_slice(bytes).map_err(|e| at(e.to_string()))?;
        if !RESOURCE_TYPES.contains(&header.kind.as_str()) {
            continue;
        }
        // Ignore large generated expansions and narratives during parsing too.
        #[derive(serde::Deserialize)]
        struct Projection {
            #[serde(rename = "expansion", default)]
            _expansion: serde::de::IgnoredAny,
            #[serde(rename = "text", default)]
            _text: serde::de::IgnoredAny,
            #[serde(flatten)]
            fields: serde_json::Map<String, Value>,
        }
        let resource: Projection = serde_json::from_slice(bytes).map_err(|e| at(e.to_string()))?;
        catalog
            .ingest(&Value::Object(resource.fields))
            .map_err(at)?;
    }
    Ok(catalog)
}

/// One canonical resource, matched by type and URL across sides.
#[derive(Debug, Clone, Serialize)]
pub struct ResourceDiff {
    pub resource_type: String,
    pub url: String,
    pub old_version: Option<String>,
    pub new_version: Option<String>,
    pub status: Status,
    pub changes: Vec<Change>,
}

impl ResourceDiff {
    pub fn worst(&self) -> Option<Severity> {
        self.changes.iter().map(|change| change.severity).max()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub old: String,
    pub new: String,
    pub resources: Vec<ResourceDiff>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn count(&self, severity: Severity) -> usize {
        self.resources
            .iter()
            .flat_map(|r| &r.changes)
            .filter(|c| c.severity == severity)
            .count()
    }

    pub fn worst(&self) -> Option<Severity> {
        self.resources.iter().filter_map(ResourceDiff::worst).max()
    }
}

/// Compare compact projections. A version bump alone is not a contract change.
pub fn diff(old_id: &str, old: &Catalog, new_id: &str, new: &Catalog) -> Report {
    let mut report = Report {
        old: old_id.into(),
        new: new_id.into(),
        resources: vec![],
        notes: vec![],
    };
    for (label, catalog) in [("old", old), ("new", new)] {
        for (kind, count) in &catalog.missing {
            report.notes.push(format!(
                "{label}: skipped {count} {kind} resource(s) without a canonical URL"
            ));
        }
        for ((_, url), entry) in &catalog.entries {
            if matches!(&entry.body, Body::Values(values) if !values.composed) {
                report.notes.push(format!(
                    "{label}: {url} has no compose; expansion membership was not evaluated"
                ));
            }
        }
    }
    for key in keys(&old.entries, &new.entries) {
        let (kind, url) = key;
        let a = old.entries.get(key);
        let b = new.entries.get(key);
        let mut changes = vec![];
        let status = match (a, b) {
            (Some(a), Some(b)) => {
                match (&a.body, &b.body) {
                    (Body::Codes(left), Body::Codes(right)) => left.compare(right, &mut changes),
                    (Body::Values(left), Body::Values(right)) => left.compare(right, &mut changes),
                    (Body::Search(left), Body::Search(right)) => left.compare(right, &mut changes),
                    (Body::Capability(left), Body::Capability(right)) => {
                        left.compare(right, &mut changes)
                    }
                    _ => unreachable!("catalog keys include resource type"),
                }
                if a.publication_status != b.publication_status {
                    emit(
                        &mut changes,
                        "publication-status-changed",
                        Warning,
                        &format!("{kind}.status"),
                        "Publication status changed",
                        a.publication_status.as_deref(),
                        b.publication_status.as_deref(),
                    );
                }
                if changes.is_empty() {
                    Status::Unchanged
                } else {
                    Status::Changed
                }
            }
            (Some(_), None) => {
                emit(
                    &mut changes,
                    "resource-removed",
                    Warning,
                    kind,
                    "Definition no longer present in this package",
                    Some(url),
                    None,
                );
                Status::Removed
            }
            (None, Some(_)) => {
                emit(
                    &mut changes,
                    "resource-added",
                    Info,
                    kind,
                    "Definition added to the package",
                    None,
                    Some(url),
                );
                Status::Added
            }
            _ => unreachable!(),
        };
        report.resources.push(ResourceDiff {
            resource_type: kind.clone(),
            url: url.clone(),
            old_version: a.and_then(|v| v.version.clone()),
            new_version: b.and_then(|v| v.version.clone()),
            status,
            changes,
        });
    }
    report
}

fn emit(
    out: &mut Vec<Change>,
    rule: &'static str,
    severity: Severity,
    path: &str,
    message: &str,
    old: Option<&str>,
    new: Option<&str>,
) {
    out.push(Change {
        rule,
        severity,
        path: path.to_owned(),
        message: message.to_owned(),
        old: old.map(str::to_owned),
        new: new.map(str::to_owned),
    });
}

fn text<'a>(resource: &'a Value, key: &str) -> &'a str {
    resource[key].as_str().unwrap_or_default().trim()
}
fn string(resource: &Value, key: &str) -> Option<String> {
    let value = text(resource, key);
    (!value.is_empty()).then(|| value.to_owned())
}
fn items<'a>(resource: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    resource[key].as_array().into_iter().flatten()
}
fn strings(resource: &Value, key: &str) -> Set {
    items(resource, key)
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn fields(resource: &Value, names: &[&'static str]) -> Fields {
    names
        .iter()
        .filter_map(|&name| {
            let value = match &resource[name] {
                Value::String(s) => s.trim().to_owned(),
                Value::Bool(b) => b.to_string(),
                _ => return None,
            };
            Some((name, value))
        })
        .collect()
}

fn keys<'a, K: Ord, V>(a: &'a BTreeMap<K, V>, b: &'a BTreeMap<K, V>) -> BTreeSet<&'a K> {
    a.keys().chain(b.keys()).collect()
}

fn compare_fields(
    old: &Fields,
    new: &Fields,
    path: &str,
    out: &mut Vec<Change>,
    classify: impl Fn(&str, Option<&str>, Option<&str>) -> (&'static str, Severity),
) {
    for key in keys(old, new) {
        let a = old.get(key).map(String::as_str);
        let b = new.get(key).map(String::as_str);
        if a != b {
            let (rule, severity) = classify(key, a, b);
            emit(
                out,
                rule,
                severity,
                &format!("{path}.{key}"),
                &format!("{key} changed"),
                a,
                b,
            );
        }
    }
}
