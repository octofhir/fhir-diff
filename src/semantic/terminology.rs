//! Terminology definitions only. Do not infer membership from a cached expansion.
use super::*;

#[derive(Debug)]
struct Concept {
    display: Option<String>,
    flags: Fields,
}

#[derive(Debug)]
pub(super) struct Codes {
    fields: Fields,
    concepts: BTreeMap<String, Concept>,
    // Keyed by child so forward references and fragment-only edges survive.
    parents: BTreeMap<String, Set>,
}

impl Codes {
    pub(super) fn read(resource: &Value) -> Result<Self, String> {
        let mut out = Self {
            fields: fields(
                resource,
                &[
                    "content",
                    "caseSensitive",
                    "hierarchyMeaning",
                    "supplements",
                    "versionNeeded",
                    "compositional",
                    "valueSet",
                ],
            ),
            concepts: BTreeMap::new(),
            parents: BTreeMap::new(),
        };
        // An implementation may use a local property code for a standard URI.
        let mut aliases = BTreeMap::new();
        for declaration in items(resource, "property") {
            let local = text(declaration, "code");
            if let Some(name) =
                text(declaration, "uri").strip_prefix("http://hl7.org/fhir/concept-properties#")
                && aliases
                    .insert(local, name)
                    .is_some_and(|previous| previous != name)
            {
                return Err(format!(
                    "{}: conflicting property definition {local}",
                    text(resource, "url")
                ));
            }
        }
        let mut stack = vec![(resource, "")];
        while let Some((item, parent)) = stack.pop() {
            for child in items(item, "concept") {
                let code = text(child, "code");
                if code.is_empty() {
                    continue;
                }
                if !parent.is_empty() {
                    out.parents
                        .entry(code.into())
                        .or_default()
                        .insert(parent.into());
                }
                let mut flags = Fields::new();
                for property in items(child, "property") {
                    let local = text(property, "code");
                    let name = aliases.get(local).copied().unwrap_or(local);
                    let (name, key) = match name {
                        "parent" | "child" => {
                            let other = text(property, "valueCode");
                            if !other.is_empty() {
                                let (parent, child) = if name == "parent" {
                                    (other, code)
                                } else {
                                    (code, other)
                                };
                                out.parents
                                    .entry(child.into())
                                    .or_default()
                                    .insert(parent.into());
                            }
                            continue;
                        }
                        "inactive" => ("inactive", "valueBoolean"),
                        "notSelectable" => ("notSelectable", "valueBoolean"),
                        "status" => ("status", "valueCode"),
                        _ => continue,
                    };
                    if let Some(value) = fields(property, &[key]).remove(key) {
                        match flags.entry(name) {
                            std::collections::btree_map::Entry::Vacant(slot) => {
                                slot.insert(value);
                            }
                            std::collections::btree_map::Entry::Occupied(slot)
                                if slot.get() != &value =>
                            {
                                return Err(format!(
                                    "{}: conflicting {name} properties of code {code}",
                                    text(resource, "url")
                                ));
                            }
                            _ => {}
                        }
                    }
                }
                let display = string(child, "display");
                match out.concepts.entry(code.into()) {
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        slot.insert(Concept { display, flags });
                    }
                    std::collections::btree_map::Entry::Occupied(slot) => {
                        let current = slot.into_mut();
                        if current.display != display || current.flags != flags {
                            return Err(format!(
                                "{}: conflicting definitions of code {code}",
                                text(resource, "url")
                            ));
                        }
                    }
                }
                stack.push((child, code));
            }
        }
        Ok(out)
    }

    pub(super) fn compare(&self, new: &Self, out: &mut Vec<Change>) {
        compare_fields(&self.fields, &new.fields, "CodeSystem", out, |_, _, _| {
            ("code-system-changed", Warning)
        });
        let complete = [self, new].iter().all(|side| {
            side.fields.get("content").is_some_and(|s| s == "complete")
                && !side.fields.contains_key("supplements")
        });
        let sensitive = [self, new].iter().all(|side| {
            side.fields
                .get("caseSensitive")
                .is_some_and(|s| s == "true")
        });
        let mut folded = None;
        for (code, old) in &self.concepts {
            let Some(next) = new.concepts.get(code) else {
                let possible_alias = !sensitive
                    && folded
                        .get_or_insert_with(|| {
                            new.concepts
                                .keys()
                                .map(|s| s.to_lowercase())
                                .collect::<Set>()
                        })
                        .contains(&code.to_lowercase());
                let severity = if complete && !possible_alias {
                    Breaking
                } else {
                    Warning
                };
                emit(
                    out,
                    "code-removed",
                    severity,
                    "CodeSystem.concept.code",
                    "Code no longer listed",
                    Some(code),
                    None,
                );
                continue;
            };
            if old.display != next.display {
                emit(
                    out,
                    "code-display-changed",
                    Info,
                    &format!("CodeSystem.concept[{code}].display"),
                    "Preferred display changed",
                    old.display.as_deref(),
                    next.display.as_deref(),
                );
            }
            if old.flags != next.flags {
                compare_fields(
                    &old.flags,
                    &next.flags,
                    &format!("CodeSystem.concept[{code}].property"),
                    out,
                    |_, _, _| ("code-property-changed", Warning),
                );
            }
        }
        let empty = Set::new();
        for code in keys(&self.parents, &new.parents) {
            // An added or removed concept is reported separately.
            if self.concepts.contains_key(code) != new.concepts.contains_key(code) {
                continue;
            }
            let before = self.parents.get(code).unwrap_or(&empty);
            let after = new.parents.get(code).unwrap_or(&empty);
            if before != after {
                emit(
                    out,
                    "code-parent-changed",
                    Warning,
                    &format!("CodeSystem.concept[{code}]"),
                    "Concept hierarchy changed",
                    Some(&serde_json::json!(before).to_string()),
                    Some(&serde_json::json!(after).to_string()),
                );
            }
        }
        for code in new
            .concepts
            .keys()
            .filter(|code| !self.concepts.contains_key(*code))
        {
            emit(
                out,
                "code-added",
                Info,
                "CodeSystem.concept.code",
                "Code added",
                None,
                Some(code),
            );
        }
    }
}

// Group codes by system and optional system version. A version is never
// stripped to turn a version change into a definite membership loss.
type Members = BTreeMap<(String, String), Set>;

#[derive(Debug, Default)]
struct Clauses {
    explicit: Members,
    dynamic: Set,
}

impl Clauses {
    fn read(compose: &Value, kind: &str) -> Self {
        let mut result = Self::default();
        for clause in items(compose, kind) {
            let system = text(clause, "system");
            let version = text(clause, "version");
            let imports = strings(clause, "valueSet");
            let filters = items(clause, "filter")
                .map(|v| (text(v, "property"), text(v, "op"), text(v, "value")))
                .collect::<BTreeSet<_>>();
            let codes: Set = items(clause, "concept")
                .filter_map(|v| string(v, "code"))
                .collect();
            if !system.is_empty() && !codes.is_empty() && imports.is_empty() && filters.is_empty() {
                result
                    .explicit
                    .entry((system.into(), version.into()))
                    .or_default()
                    .extend(codes);
            } else {
                // Preserve intersection within a clause and union between
                // clauses. Reordering imports or filters is immaterial.
                let signature = serde_json::json!({
                    "system":system,"version":version,"valueSet":imports,"filter":filters,"codes":codes
                });
                result.dynamic.insert(signature.to_string());
            }
        }
        result
    }
}

#[derive(Debug)]
pub(super) struct Values {
    pub(super) composed: bool,
    flags: Fields,
    include: Clauses,
    exclude: Clauses,
}

impl Values {
    pub(super) fn read(resource: &Value) -> Self {
        let compose = &resource["compose"];
        Self {
            composed: compose.is_object(),
            flags: fields(compose, &["inactive", "lockedDate"]),
            include: Clauses::read(compose, "include"),
            exclude: Clauses::read(compose, "exclude"),
        }
    }

    fn explicit(&self) -> bool {
        self.include.dynamic.is_empty()
            && self.exclude.dynamic.is_empty()
            && !self.include.explicit.is_empty()
            && self
                .include
                .explicit
                .keys()
                .chain(self.exclude.explicit.keys())
                .all(|(_, version)| version.is_empty())
    }

    fn ambiguous_exclusions(&self) -> impl Iterator<Item = &(String, String)> {
        self.exclude.explicit.iter().filter_map(|(key, excluded)| {
            let included = self.include.explicit.get(key)?;
            let folded: Set = excluded.iter().map(|c| c.to_lowercase()).collect();
            included
                .difference(excluded)
                .any(|code| folded.contains(&code.to_lowercase()))
                .then_some(key)
        })
    }

    pub(super) fn compare(&self, new: &Self, out: &mut Vec<Change>) {
        if !self.composed || !new.composed {
            if self.composed != new.composed {
                emit(
                    out,
                    "value-set-compose-changed",
                    Warning,
                    "ValueSet.compose",
                    "Composition availability changed",
                    self.composed.then_some("present"),
                    new.composed.then_some("present"),
                );
            }
            return;
        }
        compare_fields(
            &self.flags,
            &new.flags,
            "ValueSet.compose",
            out,
            |_, _, _| ("value-set-policy-changed", Warning),
        );
        let exact = self.explicit() && new.explicit() && self.flags == new.flags;
        // A case-only exclusion can remove a code in a case-insensitive
        // system. Keep the uncertainty local to its system and version.
        let uncertain: BTreeSet<_> = self
            .ambiguous_exclusions()
            .chain(new.ambiguous_exclusions())
            .collect();
        for (kind, left, right) in [
            ("include", &self.include, &new.include),
            ("exclude", &self.exclude, &new.exclude),
        ] {
            let path = format!("ValueSet.compose.{kind}");
            for clause in left.dynamic.difference(&right.dynamic) {
                emit(
                    out,
                    "value-set-clause-removed",
                    Warning,
                    &path,
                    "Composition clause removed; check membership with a terminology service",
                    Some(clause),
                    None,
                );
            }
            for clause in right.dynamic.difference(&left.dynamic) {
                emit(
                    out,
                    "value-set-clause-added",
                    Warning,
                    &path,
                    "Composition clause added; check membership with a terminology service",
                    None,
                    Some(clause),
                );
            }
            let empty = Set::new();
            for key in keys(&left.explicit, &right.explicit) {
                let exact = exact && !uncertain.contains(key);
                if exact && kind == "exclude" {
                    continue;
                }
                let (system, version) = key;
                let id = if version.is_empty() {
                    system.clone()
                } else {
                    format!("{system}|{version}")
                };
                let location = format!("{path}[{id}].concept.code");
                let a = left.explicit.get(key).unwrap_or(&empty);
                let b = right.explicit.get(key).unwrap_or(&empty);
                let previous = self.exclude.explicit.get(key).unwrap_or(&empty);
                let next = new.exclude.explicit.get(key).unwrap_or(&empty);
                let excluded = format!("ValueSet.compose.exclude[{id}].concept.code");
                let mut folded = None;
                for code in a {
                    if (exact && previous.contains(code))
                        || (b.contains(code) && (!exact || !next.contains(code)))
                    {
                        continue;
                    }
                    // The code system's case sensitivity is not known here.
                    let alias = exact
                        && folded
                            .get_or_insert_with(|| {
                                b.difference(next)
                                    .map(|c| c.to_lowercase())
                                    .collect::<Set>()
                            })
                            .contains(&code.to_lowercase());
                    let removed_by_exclusion = exact && b.contains(code);
                    let (severity, message) = if !exact {
                        (
                            Warning,
                            "Explicit code removed from composition; membership may differ",
                        )
                    } else if alias {
                        (
                            Warning,
                            "Code spelling changed; check code system case sensitivity",
                        )
                    } else if removed_by_exclusion {
                        (Breaking, "Code explicitly excluded from membership")
                    } else {
                        (Breaking, "Code removed from explicit membership")
                    };
                    emit(
                        out,
                        "value-set-code-removed",
                        severity,
                        if removed_by_exclusion {
                            &excluded
                        } else {
                            &location
                        },
                        message,
                        Some(code),
                        None,
                    );
                }
                for code in b {
                    if (exact && next.contains(code))
                        || (a.contains(code) && (!exact || !previous.contains(code)))
                    {
                        continue;
                    }
                    let (severity, message) = if exact {
                        (Info, "Code added to explicit membership")
                    } else {
                        (
                            Warning,
                            "Explicit code added to composition; membership may differ",
                        )
                    };
                    emit(
                        out,
                        "value-set-code-added",
                        severity,
                        if exact && a.contains(code) {
                            &excluded
                        } else {
                            &location
                        },
                        message,
                        None,
                        Some(code),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn conflicting_flags_fail_independently_of_order() {
        for (name, field, first, second) in [
            ("inactive", "valueBoolean", json!(true), json!(false)),
            ("notSelectable", "valueBoolean", json!(false), json!(true)),
            ("status", "valueCode", json!("active"), json!("retired")),
        ] {
            let system = |a: &Value, b: &Value| json!({"concept":[{"code":"A","property":[{"code":name,(field):a},{"code":name,(field):b}]}]});
            assert!(Codes::read(&system(&first, &second)).is_err());
            assert!(Codes::read(&system(&second, &first)).is_err());
            assert!(Codes::read(&system(&first, &first)).is_ok());
        }
    }

    #[test]
    fn nesting_and_declared_edges_describe_the_same_hierarchy() {
        let nested =
            Codes::read(&json!({"concept":[{"code":"P","concept":[{"code":"C"}]}]})).unwrap();
        let direct=Codes::read(&json!({"concept":[{"code":"P","property":[{"code":"child","valueCode":"C"}]},{"code":"C"}]})).unwrap();
        let parent = |code: &str| {
            Codes::read(&json!({
            "property":[{"code":"broader","uri":"http://hl7.org/fhir/concept-properties#parent"}],
            "concept":[{"code":"C","property":[{"code":"broader","valueCode":code}]},{"code":"P"}]
        })).unwrap()
        };
        let mut changes = Vec::new();
        nested.compare(&direct, &mut changes);
        direct.compare(&parent("P"), &mut changes);
        assert!(changes.is_empty(), "{changes:?}");
        nested.compare(&parent("Q"), &mut changes);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].rule, "code-parent-changed");
        assert_eq!(changes[0].path, "CodeSystem.concept[C]");
    }

    #[test]
    fn a_fragment_can_advertise_a_child_without_defining_the_child() {
        let fragment = |child: &str| {
            Codes::read(&json!({"content":"fragment","concept":[
                {"code":"P","property":[{"code":"child","valueCode":child}]}
            ]}))
            .unwrap()
        };
        let mut changes = Vec::new();
        fragment("A").compare(&fragment("B"), &mut changes);
        assert_eq!(changes.len(), 2);
        assert!(
            changes
                .iter()
                .all(|c| c.rule == "code-parent-changed" && c.severity == Warning)
        );
    }

    #[test]
    fn case_only_exclusions_make_only_their_own_system_uncertain() {
        let set = |codes: &[&str], exclude: bool, other: &str| {
            let mut compose = json!({"include":[
                {"system":"urn:s","concept":codes.iter().map(|c|json!({"code":c})).collect::<Vec<_>>()},
                {"system":"urn:t","concept":[{"code":other}]}
            ]});
            if exclude {
                compose["exclude"] = json!([{"system":"urn:s","concept":[{"code":"a"}]}]);
            }
            Values::read(&json!({"compose":compose}))
        };
        let both = set(&["A", "B"], false, "X");
        let uncertain = set(&["A", "B"], true, "X");
        let mut changes = Vec::new();
        both.compare(&uncertain, &mut changes);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].severity, Warning);
        assert!(changes[0].path.contains("exclude"));
        changes.clear();
        uncertain.compare(&set(&["B"], false, "Y"), &mut changes);
        let breaking: Vec<_> = changes.iter().filter(|c| c.severity == Breaking).collect();
        assert_eq!(breaking.len(), 1);
        assert_eq!(breaking[0].old.as_deref(), Some("X"));
    }
}
