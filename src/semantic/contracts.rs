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
            for value in old.difference(next) {
                let wildcard = next.contains("Resource")
                    || (next.contains("DomainResource")
                        && !matches!(
                            value.as_str(),
                            "Resource" | "Binary" | "Bundle" | "Parameters"
                        ));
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

// The standard extension describes a conformance obligation. Some guides
// also use it on rest.resource to qualify the entire resource type.
fn expectation(value: &Value) -> Option<String> {
    items(value, "extension")
        .find(|e| {
            text(e, "url")
                == "http://hl7.org/fhir/StructureDefinition/capabilitystatement-expectation"
        })
        .and_then(|e| string(e, "valueCode"))
}

fn removal(loss: Severity, level: Option<&str>) -> Severity {
    match level {
        None | Some("SHALL") => loss,
        Some(_) => Warning,
    }
}

fn changed_level(loss: Severity, a: Option<&str>, b: Option<&str>) -> (&'static str, Severity) {
    let severity = match (a, b) {
        (Some("SHALL"), Some("SHOULD" | "MAY" | "SHOULD-NOT")) => loss,
        _ => Warning,
    };
    ("capability-expectation-changed", severity)
}

fn canonical(url: &str) -> &str {
    url.split_once('|').map_or(url, |(base, _)| base)
}

fn pin_change(before: &str) -> (&'static str, Severity) {
    (
        "capability-pin-changed",
        if before.contains('|') { Warning } else { Info },
    )
}

// Pair references only if each side identifies one unambiguous version.
fn unique_pins(values: &Set) -> BTreeMap<&str, Option<&str>> {
    let mut map = BTreeMap::new();
    for value in values {
        map.entry(canonical(value))
            .and_modify(|entry| *entry = None)
            .or_insert(Some(value.as_str()));
    }
    map
}

#[derive(Debug, Default)]
struct Surface {
    fields: Fields,
    lists: BTreeMap<&'static str, Set>,
    levels: BTreeMap<&'static str, BTreeMap<String, String>>,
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
        if let Some(level) = expectation(item) {
            out.fields.insert("expectation", level);
        }
        for name in [
            "supportedProfile",
            "searchInclude",
            "searchRevInclude",
            "referencePolicy",
        ] {
            out.lists.insert(name, strings(item, name));
        }
        let mut interactions = Set::new();
        for entry in items(item, "interaction") {
            if let Some(code) = string(entry, "code") {
                if let Some(level) = expectation(entry) {
                    out.levels
                        .entry("interaction")
                        .or_default()
                        .insert(code.clone(), level);
                }
                interactions.insert(code);
            }
        }
        out.lists.insert("interaction", interactions);
        for field in ["searchInclude", "searchRevInclude"] {
            for (entry, metadata) in items(item, field).zip(items(item, &format!("_{field}"))) {
                if let (Some(value), Some(level)) = (entry.as_str(), expectation(metadata)) {
                    out.levels
                        .entry(field)
                        .or_default()
                        .insert(value.to_owned(), level);
                }
            }
        }
        for kind in ["searchParam", "operation"] {
            for entry in items(item, kind) {
                if let Some(name) = string(entry, "name") {
                    let mut definition = fields(entry, &["definition", "type"]);
                    if let Some(level) = expectation(entry) {
                        definition.insert("expectation", level);
                    }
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

    fn level(&self, name: &str, value: &str) -> Option<&str> {
        self.levels.get(name)?.get(value).map(String::as_str)
    }

    fn loss(&self, loss: Severity) -> Severity {
        removal(loss, self.fields.get("expectation").map(String::as_str))
    }

    fn compare(
        &self,
        new: &Self,
        path: &str,
        loss: Severity,
        globals: (&Self, &Self),
        out: &mut Vec<Change>,
    ) {
        let loss = self.loss(loss);
        compare_fields(&self.fields, &new.fields, path, out, |key, a, b| {
            if key == "expectation" {
                return changed_level(loss, a, b);
            }
            match (a, b) {
                (Some("true"), Some("false")) => ("capability-restricted", loss),
                (Some("false"), Some("true")) => ("capability-relaxed", Info),
                _ => ("capability-policy-changed", Warning),
            }
        });
        for (&name, old) in &self.lists {
            let next = &new.lists[name];
            let location = format!("{path}.{name}");
            for value in old.intersection(next) {
                let a = self.level(name, value);
                let b = new.level(name, value);
                if a != b {
                    let (rule, severity) = changed_level(loss, a, b);
                    emit(
                        out,
                        rule,
                        severity,
                        &format!("{location}[{value}].expectation"),
                        "Conformance expectation changed",
                        a,
                        b,
                    );
                }
            }
            let mut paired = BTreeSet::new();
            if name == "supportedProfile" && old != next {
                let pins = unique_pins(next);
                for (base, before) in unique_pins(old) {
                    if let (Some(a), Some(Some(b))) = (before, pins.get(base))
                        && a != *b
                    {
                        let (rule, severity) = pin_change(a);
                        emit(
                            out,
                            rule,
                            severity,
                            &location,
                            "Supported profile version pin changed",
                            Some(a),
                            Some(b),
                        );
                        paired.insert(a);
                        paired.insert(*b);
                    }
                }
            }
            for value in old.difference(next) {
                if paired.contains(value.as_str()) {
                    continue;
                }
                let loss = removal(loss, self.level(name, value));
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
                if paired.contains(value.as_str()) {
                    continue;
                }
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
            // Global search parameters apply to every resource. A system
            // operation may instead be system-only (see OperationDefinition).
            let mut before = self.definitions.get(key);
            let mut after = new.definitions.get(key);
            if *kind == "searchParam" {
                before = before.or_else(|| globals.0.definitions.get(key));
                after = after.or_else(|| globals.1.definitions.get(key));
            }
            let loss = removal(
                loss,
                before
                    .and_then(|fields| fields.get("expectation"))
                    .map(String::as_str),
            );
            match (before, after) {
                (Some(a), Some(b)) => compare_fields(a, b, &location, out, |field, a, b| {
                    if field == "expectation" {
                        return changed_level(loss, a, b);
                    }
                    if field == "definition"
                        && let (Some(old), Some(new)) = (a, b)
                        && canonical(old) == canonical(new)
                    {
                        return pin_change(old);
                    }
                    let severity = if field == "type" && a.is_some() && b.is_some() {
                        loss
                    } else {
                        Warning
                    };
                    ("capability-definition-changed", severity)
                }),
                (Some(a), None) => {
                    emit(
                        out,
                        "capability-removed",
                        if *kind == "operation"
                            && globals.1.definitions.get(key).is_some_and(|global| {
                                global.get("definition") == a.get("definition")
                            })
                        {
                            Warning
                        } else {
                            loss
                        },
                        &location,
                        &format!("Advertised {kind} removed"),
                        Some(name),
                        None,
                    )
                }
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
        // Unlike imports, instantiates permits implementing a subset.
        let direct = new.lists["imports"].is_empty();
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
                    (Some(a), Some(b)) => a.compare(b, &location, loss, (&old[""], &next[""]), out),
                    (Some(a), None) => emit(
                        out,
                        "capability-resource-removed",
                        a.loss(loss),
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
