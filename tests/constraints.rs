use fhir_diff::{Definition, Filter, Loaded, Package, Pool, Report, Severity, diff};
use serde_json::{Value, json};

const CORE: &str = "http://hl7.org/fhir/StructureDefinition/Observation";
const BASE: &str = "https://example.org/StructureDefinition/Base";
const CHILD: &str = "https://example.org/StructureDefinition/Child";

fn definition(url: &str, version: &str, base: &str, elements: Value) -> Definition {
    let name = url.rsplit('/').next().unwrap();
    Definition {
        file: format!("StructureDefinition-{name}.json"),
        json: json!({
            "resourceType":"StructureDefinition", "id":name, "name":name, "version":version,
            "url":url, "status":"active","kind":"resource","type":"Observation",
            "baseDefinition":base,"derivation":"constraint","abstract":false,
            "differential":{"element":elements}
        }),
    }
}

fn package(name: &str, version: &str, definition: Definition) -> Package {
    Package {
        name: name.into(),
        version: version.into(),
        fhir_versions: vec!["4.0.1".into()],
        definitions: vec![definition],
        ..Package::default()
    }
}

fn ig(base: &str, elements: Value, dependencies: Vec<Package>) -> Loaded {
    Loaded {
        package: package("ig", "2.0.0", definition(CHILD, "1", base, elements)),
        dependencies,
    }
}

fn source(version: &str, n: i32) -> Package {
    package(
        "base",
        &format!("{version}.0.0"),
        definition(
            BASE,
            version,
            CORE,
            json!([
                {"id":"Observation","path":"Observation","constraint":[
                    {"key":"inherited","severity":"error","human":"Example","expression":format!("note.count() <= {n}")}
                ]},
                {"id":"Observation.note","path":"Observation.note","min":n},
                {"id":"Observation.note.text","path":"Observation.note.text","maxLength":100-n}
            ]),
        ),
    )
}

fn compare(old: &Loaded, new: &Loaded) -> Report {
    diff(
        "old",
        &Pool::new(old),
        "new",
        &Pool::new(new),
        &Filter::default(),
    )
}

fn direct(old: Value, new: Value) -> Report {
    compare(&ig(CORE, old, vec![]), &ig(CORE, new, vec![]))
}

fn has(report: &Report, rule: &str, path: &str) -> bool {
    report
        .profiles
        .iter()
        .flat_map(|p| &p.changes)
        .any(|c| c.rule == rule && c.path == path)
}

#[test]
fn pins_apply_to_inherited_invariants_cardinality_and_bounds_in_any_order() {
    let old = ig(
        &format!("{BASE}|1"),
        json!([]),
        vec![source("1", 0), source("2", 1)],
    );
    let mut new = old.clone();
    new.dependencies.reverse();
    assert!(compare(&old, &new).profiles[0].changes.is_empty());
    new.package.definitions[0].json["baseDefinition"] = json!(format!("{BASE}|2"));
    let report = compare(&old, &new);
    assert!(report.notes.is_empty(), "{report:#?}");
    assert!(
        has(&report, "min-increased", "Observation.note"),
        "{report:#?}"
    );
    assert!(has(&report, "invariant-changed", "Observation"));
    assert!(has(&report, "bound-tightened", "Observation.note.text"));
    new.dependencies.reverse();
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        serde_json::to_value(compare(&old, &new)).unwrap()
    );
}

#[test]
fn ambiguous_unversioned_and_duplicate_versioned_bases_are_not_chosen_by_order() {
    for (base, other) in [(BASE.to_owned(), "2"), (format!("{BASE}|1"), "1")] {
        let mut old = ig(&base, json!([]), vec![source("1", 0), source(other, 1)]);
        let pool = Pool::new(&old);
        assert_eq!(pool.type_of(&base), None);
        old.dependencies.reverse();
        let report = diff("old", &pool, "new", &Pool::new(&old), &Filter::default());
        assert!(report.profiles[0].changes.is_empty(), "{report:#?}");
        assert!(report.notes.iter().all(|s| s.contains("ambiguous")));
        assert_eq!(report.notes.len(), 2);
    }
}

#[test]
fn incompatible_package_or_canonical_cannot_be_borrowed() {
    let other = ig(BASE, json!([]), vec![source("2", 1)]);
    for base in [BASE.to_owned(), format!("{BASE}|1")] {
        let mut old = ig(&base, json!([]), vec![]);
        if base == BASE {
            old.package
                .dependencies
                .insert("base".into(), "1.0.0".into());
        }
        let (pool, _) = Pool::pair(&old, &other);
        assert!(pool.borrowed.is_empty());
        assert!(
            !pool.profiles()[0]
                .tree
                .constraints
                .contains_key("inherited")
        );
        assert!(pool.missing.borrow().contains(&base));
    }
}

#[test]
fn manifest_pin_is_not_a_structure_definition_version() {
    let mut old = ig(BASE, json!([]), vec![source("1", 0), source("2", 1)]);
    old.package
        .dependencies
        .insert("base".into(), "1.0.0".into());
    let pool = Pool::new(&old);
    assert_eq!(
        pool.profiles()[0].tree.constraints["inherited"].expression,
        "note.count() <= 0"
    );
    assert_eq!(pool.type_of(&format!("{BASE}|1.0.0")), None);
    assert_eq!(
        pool.type_of(&format!("{BASE}|1")).as_deref(),
        Some("Observation")
    );
    assert_eq!(pool.type_of(&format!("{CORE}|5.0.0")), None);
    assert_eq!(
        pool.type_of(&format!("{CORE}|4.0.1")).as_deref(),
        Some("Observation")
    );
}

#[test]
fn duplicate_root_canonicals_do_not_turn_into_false_profile_removals() {
    let old = ig(CORE, json!([]), vec![]);
    let mut new = old.clone();
    new.package
        .definitions
        .push(definition(CHILD, "2", CORE, json!([])));
    let report = compare(&old, &new);
    assert!(report.profiles.is_empty());
    assert!(report.notes.iter().any(|n| n.contains("ambiguous profile")));
}

fn invariant(path: &str, severity: &str, expression: &str) -> Value {
    json!({"id":path,"path":path,"constraint":[{"key":"local","severity":severity,"human":"Example","expression":expression}]})
}

#[test]
fn moving_a_rule_cannot_rewrite_literals_variables_or_sibling_contexts() {
    for (old_path, old, new) in [
        ("Observation", "note.text = 'note.test'", "text = 'test'"),
        ("Observation", "%note.text.exists()", "%text.exists()"),
        (
            "Observation",
            "note.where(note.text.exists()).exists()",
            "where(text.exists()).exists()",
        ),
        ("Observation.code", "text.exists()", "text.exists()"),
    ] {
        let report = direct(
            json!([invariant(old_path, "error", old)]),
            json!([invariant("Observation.note", "error", new)]),
        );
        assert!(
            has(&report, "invariant-changed", "Observation.note"),
            "{report:#?}"
        );
    }
}

#[test]
fn changed_and_promoted_moved_rules_report_both_changes() {
    let report = direct(
        json!([invariant("Observation", "warning", "note.text.exists()")]),
        json!([invariant("Observation.note", "error", "text.empty()")]),
    );
    assert!(has(&report, "invariant-promoted", "Observation.note"));
    assert!(has(&report, "invariant-changed", "Observation.note"));
    assert_eq!(report.worst(), Some(Severity::Breaking));
}

fn extensions(field: &str, url: &str, ordered: bool, reversed: bool) -> Value {
    let path = format!("Observation.{field}");
    let mut elements = vec![
        json!({"id":path,"path":path,"slicing":{"ordered":ordered,"rules":"open","discriminator":[{"type":"value","path":"url"}]}}),
    ];
    for name in if reversed { ["b", "a"] } else { ["a", "b"] } {
        let profile = if name == "a" {
            url
        } else {
            "https://example.org/b"
        };
        elements.push(
            json!({"id":format!("{path}:{name}"),"path":path,"sliceName":name,
            "min":0,"max":"1","type":[{"code":"Extension","profile":[profile]}]}),
        );
    }
    json!(elements)
}

#[test]
fn same_slice_name_does_not_hide_a_changed_extension_profile() {
    for field in ["extension", "modifierExtension"] {
        let report = direct(
            extensions(field, "https://example.org/v1", false, false),
            extensions(field, "https://example.org/v2", false, false),
        );
        assert!(
            has(
                &report,
                "extension-profile-changed",
                &format!("Observation.{field}:a")
            ),
            "{report:#?}"
        );
    }
}

#[test]
fn order_of_named_slices_matters_only_in_ordered_slicing() {
    for ordered in [false, true] {
        let report = direct(
            extensions("extension", "https://example.org/a", ordered, false),
            extensions("extension", "https://example.org/a", ordered, true),
        );
        assert_eq!(
            has(&report, "slice-order-changed", "Observation.extension"),
            ordered,
            "{report:#?}"
        );
    }
}

#[test]
fn inherited_pattern_and_exact_fixed_value_are_different() {
    let pattern = json!([{"id":"Observation.code","path":"Observation.code","patternCodeableConcept":{"text":"ABC"}}]);
    let fixed = json!([{"id":"Observation.code","path":"Observation.code","fixedCodeableConcept":{"text":"ABC"}}]);
    let base = package("base", "1.0.0", definition(BASE, "1", CORE, pattern));
    let old = ig(BASE, json!([]), vec![base.clone()]);
    let new = ig(BASE, fixed, vec![base]);
    let stricter = compare(&old, &new);
    assert!(
        has(&stricter, "pattern-tightened", "Observation.code"),
        "{stricter:#?}"
    );
    assert_eq!(stricter.worst(), Some(Severity::Breaking));
    assert!(has(
        &compare(&new, &old),
        "pattern-relaxed",
        "Observation.code"
    ));
}

#[test]
fn inherited_extension_slice_can_be_prohibited_without_repeating_the_profile() {
    let common = package(
        "base",
        "1.0.0",
        definition(
            BASE,
            "1",
            CORE,
            extensions("extension", "https://example.org/a", false, false),
        ),
    );
    let old = ig(BASE, json!([]), vec![common.clone()]);
    let new = ig(
        BASE,
        json!([
            {"id":"Observation.extension:a","path":"Observation.extension","sliceName":"a","min":0,"max":"0"}
        ]),
        vec![common],
    );
    let report = compare(&old, &new);
    assert!(
        has(&report, "max-decreased", "Observation.extension:a"),
        "{report:#?}"
    );
    assert!(!has(
        &report,
        "extension-profile-removed",
        "Observation.extension:a"
    ));
}

#[test]
fn repeated_keys_do_not_pair_unrelated_invariants() {
    let old = json!([
        invariant("Observation.code", "error", "text.exists()"),
        invariant("Observation.note", "error", "text.exists()")
    ]);
    let new = json!([
        invariant("Observation.method", "error", "text.exists()"),
        invariant("Observation.bodySite", "error", "text.exists()")
    ]);
    let report = direct(old, new);
    assert!(
        has(&report, "invariant-added", "Observation.method"),
        "{report:#?}"
    );
    assert!(has(&report, "invariant-removed", "Observation.code"));
}

#[test]
fn a_snapshot_cannot_override_the_selected_base_with_a_stale_invariant() {
    let mut old = ig(BASE, json!([]), vec![source("1", 0)]);
    let mut snapshot = invariant("Observation", "error", "note.count() <= 0");
    snapshot["constraint"][0]["key"] = json!("inherited");
    snapshot["constraint"][0]["source"] = json!(BASE);
    old.package.definitions[0].json["snapshot"] = json!({"element":[snapshot]});
    let mut new = old.clone();
    new.dependencies = vec![source("2", 1)];
    let report = compare(&old, &new);
    assert!(
        has(&report, "invariant-changed", "Observation"),
        "{report:#?}"
    );
}

#[test]
fn extension_profile_alternatives_are_unordered_and_pins_are_distinct() {
    let a = "https://example.org/a";
    let b = "https://example.org/other";
    let variants = |urls: Value| {
        let mut definition = extensions("extension", a, false, false);
        definition[1]["type"][0]["profile"] = urls;
        definition
    };
    let report = direct(variants(json!([a, b])), variants(json!([b, a])));
    assert!(report.profiles[0].changes.is_empty(), "{report:#?}");
    let pin = direct(variants(json!([a])), variants(json!([format!("{a}|1")])));
    assert_eq!(pin.worst(), Some(Severity::Warning));
    assert!(has(
        &pin,
        "extension-version-changed",
        "Observation.extension:a"
    ));
    let wider = direct(variants(json!([a])), variants(json!([a, b])));
    assert!(has(
        &wider,
        "extension-profile-relaxed",
        "Observation.extension:a"
    ));
    let narrower = direct(variants(json!([a, b])), variants(json!([a])));
    assert!(has(
        &narrower,
        "extension-profile-changed",
        "Observation.extension:a"
    ));
}
