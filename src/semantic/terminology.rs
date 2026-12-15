//! Terminology definitions only. Do not infer membership from a cached expansion.
use super::*;

#[derive(Debug)]
struct Concept {
    display: Option<String>,
    parents: Set,
    flags: Fields,
}

#[derive(Debug)]
pub(super) struct Codes {
    fields: Fields,
    concepts: BTreeMap<String, Concept>,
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
        };
        let mut stack = vec![(resource, "")];
        while let Some((item, parent)) = stack.pop() {
            for child in items(item, "concept") {
                let code = text(child, "code");
                if code.is_empty() {
                    continue;
                }
                let mut flags = Fields::new();
                for property in items(child, "property") {
                    let (name, key) = match text(property, "code") {
                        "inactive" => ("inactive", "valueBoolean"),
                        "notSelectable" => ("notSelectable", "valueBoolean"),
                        "status" => ("status", "valueCode"),
                        _ => continue,
                    };
                    if let Some(value) = fields(property, &[key]).remove(key) {
                        flags.insert(name, value);
                    }
                }
                let display = string(child, "display");
                let entry = match out.concepts.entry(code.into()) {
                    std::collections::btree_map::Entry::Vacant(slot) => slot.insert(Concept {
                        display,
                        flags,
                        parents: Set::new(),
                    }),
                    std::collections::btree_map::Entry::Occupied(slot) => {
                        let current = slot.into_mut();
                        if current.display != display || current.flags != flags {
                            return Err(format!(
                                "{}: conflicting definitions of code {code}",
                                text(resource, "url")
                            ));
                        }
                        current
                    }
                };
                if !parent.is_empty() {
                    entry.parents.insert(parent.to_owned());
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
            if old.parents != next.parents {
                emit(
                    out,
                    "code-parent-changed",
                    Warning,
                    &format!("CodeSystem.concept[{code}]"),
                    "Concept hierarchy changed",
                    Some(&serde_json::json!(old.parents).to_string()),
                    Some(&serde_json::json!(next.parents).to_string()),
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
            if exact && kind == "exclude" {
                continue;
            }
            let empty = Set::new();
            for key in keys(&left.explicit, &right.explicit) {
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
