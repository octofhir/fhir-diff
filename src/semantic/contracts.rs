//! Search and REST contracts are scoped to the advertised mode and resource.
use super::*;

#[derive(Debug)]
pub(super) struct Search {
    fields: Fields,
    lists: BTreeMap<&'static str, Set>,
}

impl Search {
    pub(super) fn read(resource: &Value) -> Self {
        let fields = fields(
            resource,
            &[
                "code",
                "type",
                "expression",
                "multipleAnd",
                "multipleOr",
                "processingMode",
                "derivedFrom",
            ],
        );
        let mut lists: BTreeMap<_, _> = ["base", "target", "comparator", "modifier", "chain"]
            .into_iter()
            .map(|key| (key, strings(resource, key)))
            .collect();
        // Component order determines the order of a composite query's values.
        for (index, item) in items(resource, "component").enumerate() {
            lists.entry("component").or_default().insert(
                serde_json::json!([index, text(item, "definition"), text(item, "expression")])
                    .to_string(),
            );
        }
        Self { fields, lists }
    }

    pub(super) fn compare(&self, new: &Self, out: &mut Vec<Change>) {
        compare_fields(
            &self.fields,
            &new.fields,
            "SearchParameter",
            out,
            |key, a, b| match key {
                "code" if a.is_some() && b.is_some() => ("search-code-changed", Breaking),
                "type" if a.is_some() && b.is_some() => ("search-type-changed", Breaking),
                "expression" => ("search-expression-changed", Warning),
                "multipleOr" | "multipleAnd" if a == Some("true") && b == Some("false") => {
                    ("search-multiple-restricted", Breaking)
                }
                "multipleOr" | "multipleAnd" if a == Some("false") && b == Some("true") => {
                    ("search-multiple-relaxed", Info)
                }
                _ => ("search-definition-changed", Warning),
            },
        );
        let empty = Set::new();
        for &field in keys(&self.lists, &new.lists) {
            let old = self.lists.get(field).unwrap_or(&empty);
            let next = new.lists.get(field).unwrap_or(&empty);
            if old == next {
                continue;
            }
            let path = format!("SearchParameter.{field}");
            let wildcard = next.contains("Resource") || next.contains("DomainResource");
            for value in old.difference(next) {
                let (rule, severity) = match field {
                    "base" if !next.is_empty() && !wildcard => ("search-base-removed", Breaking),
                    "target" if !next.is_empty() && !wildcard => {
                        ("search-target-removed", Breaking)
                    }
                    "comparator" | "modifier" | "chain"
                        if !next.is_empty() && !next.contains("*") =>
                    {
                        ("search-option-removed", Breaking)
                    }
                    _ => ("search-option-removed", Warning),
                };
                emit(
                    out,
                    rule,
                    severity,
                    &path,
                    &format!("Search {field} removed"),
                    Some(value),
                    None,
                );
            }
            for value in next.difference(old) {
                let severity = if field == "component" || (field != "base" && old.is_empty()) {
                    Warning
                } else {
                    Info
                };
                emit(
                    out,
                    "search-option-added",
                    severity,
                    &path,
                    &format!("Search {field} added"),
                    None,
                    Some(value),
                );
            }
        }
    }
}

#[derive(Debug, Default)]
struct Surface {
    fields: Fields,
    lists: BTreeMap<&'static str, Set>,
    // The same name may occur as an operation and as a search parameter.
    definitions: BTreeMap<(&'static str, String), Fields>,
}

impl Surface {
    fn read(item: &Value) -> Result<Self, String> {
        let mut out = Self {
            fields: fields(
                item,
                &[
                    "profile",
                    "versioning",
                    "readHistory",
                    "updateCreate",
                    "conditionalCreate",
                    "conditionalRead",
                    "conditionalUpdate",
                    "conditionalDelete",
                    "conditionalPatch",
                ],
            ),
            ..Self::default()
        };
        for name in [
            "supportedProfile",
            "searchInclude",
            "searchRevInclude",
            "referencePolicy",
        ] {
            out.lists.insert(name, strings(item, name));
        }
        out.lists.insert(
            "interaction",
            items(item, "interaction")
                .filter_map(|v| string(v, "code"))
                .collect(),
        );
        for kind in ["searchParam", "operation"] {
            for entry in items(item, kind) {
                if let Some(name) = string(entry, "name") {
                    let definition = fields(entry, &["definition", "type"]);
                    let key = (kind, name);
                    if let Some(existing) = out.definitions.get(&key)
                        && existing != &definition
                    {
                        return Err(format!("ambiguous {kind} {} in the same REST scope", key.1));
                    }
                    out.definitions.insert(key, definition);
                }
            }
        }
        Ok(out)
    }

    fn compare(
        &self,
        new: &Self,
        path: &str,
        loss: Severity,
        global: Option<&Self>,
        out: &mut Vec<Change>,
    ) {
        compare_fields(&self.fields, &new.fields, path, out, |_, a, b| {
            match (a, b) {
                (Some("true"), Some("false")) => ("capability-restricted", loss),
                (Some("false"), Some("true")) => ("capability-relaxed", Info),
                _ => ("capability-policy-changed", Warning),
            }
        });
        for (&name, old) in &self.lists {
            let next = &new.lists[name];
            if old == next {
                continue;
            }
            let location = format!("{path}.{name}");
            for value in old.difference(next) {
                let severity = match name {
                    "interaction" => loss,
                    "searchInclude" | "searchRevInclude"
                        if !next.contains("*")
                            && !next.iter().any(|pattern| {
                                pattern
                                    .strip_suffix('*')
                                    .is_some_and(|prefix| value.starts_with(prefix))
                            }) =>
                    {
                        loss
                    }
                    _ => Warning,
                };
                emit(
                    out,
                    "capability-removed",
                    severity,
                    &location,
                    &format!("Advertised {name} removed"),
                    Some(value),
                    None,
                );
            }
            for value in next.difference(old) {
                emit(
                    out,
                    "capability-added",
                    Info,
                    &location,
                    &format!("Advertised {name} added"),
                    None,
                    Some(value),
                );
            }
        }
        for key in keys(&self.definitions, &new.definitions) {
            let (kind, name) = key;
            let location = format!("{path}.{kind}[{name}]");
            let fallback = global
                .filter(|_| *kind == "searchParam")
                .and_then(|g| g.definitions.get(key));
            match (
                self.definitions.get(key),
                new.definitions.get(key).or(fallback),
            ) {
                (Some(a), Some(b)) => compare_fields(a, b, &location, out, |field, a, b| {
                    let severity = if field == "type" && a.is_some() && b.is_some() {
                        loss
                    } else {
                        Warning
                    };
                    ("capability-definition-changed", severity)
                }),
                (Some(_), None) => emit(
                    out,
                    "capability-removed",
                    loss,
                    &location,
                    &format!("Advertised {kind} removed"),
                    Some(name),
                    None,
                ),
                (None, Some(_)) => emit(
                    out,
                    "capability-added",
                    Info,
                    &location,
                    &format!("Advertised {kind} added"),
                    None,
                    Some(name),
                ),
                _ => unreachable!(),
            }
        }
    }
}

#[derive(Debug)]
pub(super) struct Capability {
    fields: Fields,
    lists: BTreeMap<&'static str, Set>,
    rest: BTreeMap<String, BTreeMap<String, Surface>>,
}

impl Capability {
    pub(super) fn read(resource: &Value) -> Result<Self, String> {
        let mut rest = BTreeMap::new();
        for endpoint in items(resource, "rest") {
            let mode = text(endpoint, "mode");
            let mut surfaces = BTreeMap::new();
            surfaces.insert(String::new(), Surface::read(endpoint)?);
            for entry in items(endpoint, "resource") {
                let resource_type = text(entry, "type");
                if resource_type.is_empty()
                    || surfaces
                        .insert(resource_type.to_owned(), Surface::read(entry)?)
                        .is_some()
                {
                    return Err(format!(
                        "{}: ambiguous REST {mode} resource type {resource_type}",
                        text(resource, "url")
                    ));
                }
            }
            if rest.insert(mode.to_owned(), surfaces).is_some() {
                return Err(format!(
                    "{}: ambiguous REST mode {mode}",
                    text(resource, "url")
                ));
            }
        }
        let mut lists: BTreeMap<_, _> = [
            "patchFormat",
            "imports",
            "instantiates",
            "implementationGuide",
        ]
        .into_iter()
        .map(|key| (key, strings(resource, key)))
        .collect();
        lists.insert(
            "format",
            items(resource, "format")
                .filter_map(Value::as_str)
                .map(|s| match s {
                    "application/fhir+json" | "application/json" | "application/json+fhir" => {
                        "json".to_owned()
                    }
                    "application/fhir+xml" | "application/xml" | "application/xml+fhir" => {
                        "xml".to_owned()
                    }
                    _ => s.to_owned(),
                })
                .collect(),
        );
        Ok(Self {
            fields: fields(resource, &["fhirVersion", "kind"]),
            lists,
            rest,
        })
    }

    pub(super) fn compare(&self, new: &Self, out: &mut Vec<Change>) {
        compare_fields(
            &self.fields,
            &new.fields,
            "CapabilityStatement",
            out,
            |_, _, _| ("capability-policy-changed", Warning),
        );
        // An imported statement may provide support omitted from local entries.
        let direct = [self, new]
            .iter()
            .all(|side| side.lists["imports"].is_empty() && side.lists["instantiates"].is_empty());
        for (&name, old) in &self.lists {
            let next = &new.lists[name];
            if old == next {
                continue;
            }
            let path = format!("CapabilityStatement.{name}");
            let format = matches!(name, "format" | "patchFormat");
            for value in old.difference(next) {
                let severity = if format && direct && !next.is_empty() {
                    Breaking
                } else {
                    Warning
                };
                emit(
                    out,
                    "capability-removed",
                    severity,
                    &path,
                    &format!("{name} removed"),
                    Some(value),
                    None,
                );
            }
            for value in next.difference(old) {
                emit(
                    out,
                    "capability-added",
                    if format { Info } else { Warning },
                    &path,
                    &format!("{name} added"),
                    None,
                    Some(value),
                );
            }
        }
        for mode in keys(&self.rest, &new.rest) {
            let root = format!("CapabilityStatement.rest[{mode}]");
            let loss = if direct && mode == "server" {
                Breaking
            } else {
                Warning
            };
            let (old, next) = match (self.rest.get(mode), new.rest.get(mode)) {
                (Some(old), Some(next)) => (old, next),
                (Some(_), None) => {
                    emit(
                        out,
                        "capability-mode-removed",
                        loss,
                        &root,
                        "REST mode removed",
                        Some(mode),
                        None,
                    );
                    continue;
                }
                (None, Some(_)) => {
                    emit(
                        out,
                        "capability-mode-added",
                        Info,
                        &root,
                        "REST mode added",
                        None,
                        Some(mode),
                    );
                    continue;
                }
                _ => unreachable!(),
            };
            for key in keys(old, next) {
                let location = if key.is_empty() {
                    root.clone()
                } else {
                    format!("{root}.resource[{key}]")
                };
                match (old.get(key), next.get(key)) {
                    (Some(a), Some(b)) => a.compare(b, &location, loss, next.get(""), out),
                    (Some(_), None) => emit(
                        out,
                        "capability-resource-removed",
                        loss,
                        &location,
                        "REST resource removed",
                        Some(key),
                        None,
                    ),
                    (None, Some(_)) => emit(
                        out,
                        "capability-resource-added",
                        Info,
                        &location,
                        "REST resource added",
                        None,
                        Some(key),
                    ),
                    _ => unreachable!(),
                }
            }
        }
    }
}
