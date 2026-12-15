//! The diff of two small packages (`tests/fixtures/{old,new}`): one profile changed in every
//! way a rule names, one removed, one added; and the three report formats.

use fhir_diff::{Filter, Pool, Report, Severity, Status, diff, load, report};

fn fixture() -> Report {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/old")).expect("old package");
    let new = load(&format!("{root}/tests/fixtures/new")).expect("new package");
    diff(
        &old.package.id(),
        &Pool::new(&old),
        &new.package.id(),
        &Pool::new(&new),
        &Filter::default(),
    )
}

fn change<'a>(report: &'a Report, rule: &str, path: &str) -> Option<&'a fhir_diff::Change> {
    report
        .profiles
        .iter()
        .flat_map(|p| &p.changes)
        .find(|c| c.rule == rule && c.path == path)
}

#[test]
fn every_kind_of_change_is_classified() {
    let report = fixture();
    let expect = |rule: &str, path: &str, severity: Severity| {
        let found = change(&report, rule, path)
            .unwrap_or_else(|| panic!("{rule} at {path} in {:#?}", report.profiles));
        assert_eq!(found.severity, severity, "{rule} at {path}");
    };
    expect("min-increased", "Patient.identifier", Severity::Breaking);
    expect("max-decreased", "Patient.name", Severity::Breaking);
    expect("must-support-added", "Patient.name", Severity::Breaking);
    expect("binding-stronger", "Patient.gender", Severity::Breaking);
    expect("invariant-added", "Patient", Severity::Breaking);
    expect("type-removed", "Patient.deceased", Severity::Breaking);
    expect(
        "target-narrowed",
        "Patient.generalPractitioner",
        Severity::Warning,
    );
    expect(
        "target-removed",
        "Patient.generalPractitioner",
        Severity::Breaking,
    );
    // Unchanged elements say nothing.
    assert!(change(&report, "must-support-added", "Patient.identifier").is_none());
}

#[test]
fn profiles_are_matched_by_url() {
    let report = fixture();
    let status = |name: &str| {
        report
            .profiles
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.status)
    };
    assert_eq!(status("ExamplePatient"), Some(Status::Changed));
    assert_eq!(status("Retired"), Some(Status::Removed));
    assert_eq!(status("ExamplePractitioner"), Some(Status::Added));
    assert_eq!(report.worst(), Some(Severity::Breaking));
    assert!(change(&report, "profile-removed", "Observation").is_some());
}

#[test]
fn reports_render() {
    let report = fixture();
    let markdown = report::markdown(&report, Severity::Info);
    assert!(markdown.starts_with("# fhir-diff: example.pkg@1.0.0 → example.pkg@2.0.0"));
    assert!(markdown.contains("| **breaking** | `min-increased` | `Patient.identifier` |"));

    let text = report::text(&report, Severity::Info);
    assert!(text.starts_with("fhir-diff example.pkg@1.0.0 → example.pkg@2.0.0\n"));
    assert!(
        text.lines().any(|l| l.contains("breaking")
            && l.contains("min-increased")
            && l.contains("Patient.identifier")),
        "{text}"
    );
    assert!(
        text.contains(" profiles: 1 added, 1 removed, 1 changed; "),
        "{text}"
    );

    let json: serde_json::Value = serde_json::from_str(&report::json(&report)).unwrap();
    assert_eq!(json["old"], "example.pkg@1.0.0");

    let sarif: serde_json::Value =
        serde_json::from_str(&report::sarif(&report, Severity::Breaking)).unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert!(!results.is_empty());
    assert!(results.iter().all(|r| r["level"] == "error"));
    let located = &results[0]["locations"][0];
    assert!(
        located["physicalLocation"]["artifactLocation"]["uri"]
            .as_str()
            .unwrap()
            .starts_with("package/StructureDefinition-")
    );
}

#[test]
fn a_filter_limits_the_profiles() {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/old")).unwrap();
    let new = load(&format!("{root}/tests/fixtures/new")).unwrap();
    let report = diff(
        "old",
        &Pool::new(&old),
        "new",
        &Pool::new(&new),
        &Filter {
            profiles: vec!["ExamplePractitioner".into()],
        },
    );
    assert_eq!(report.profiles.len(), 1);
    assert_eq!(report.worst(), Some(Severity::Info));
}

/// A base the old package does not provide (US Core 6.1.0 bases a profile on SDC without
/// listing SDC) is taken from the new package's, so the base's own constraints are not reported
/// as changes of the profile.
#[test]
fn a_missing_base_is_taken_from_the_other_package() {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/borrow/old")).unwrap();
    let new = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
    let (old_pool, new_pool) = Pool::pair(&old, &new);
    let report = diff("old", &old_pool, "new", &new_pool, &Filter::default());
    let derived = report
        .profiles
        .iter()
        .find(|p| p.url.ends_with("/derived-obs"))
        .expect("derived-obs");
    assert!(derived.changes.is_empty(), "{:#?}", derived.changes);
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.contains("base-obs") && note.contains("taken from new")),
        "{:?}",
        report.notes
    );

    // Without the other package the profile is compared over the core type.
    let report = diff(
        "old",
        &Pool::new(&old),
        "new",
        &Pool::new(&new),
        &Filter::default(),
    );
    let derived = report
        .profiles
        .iter()
        .find(|p| p.url.ends_with("/derived-obs"))
        .expect("derived-obs");
    assert!(
        derived.changes.iter().any(|c| c.rule == "min-increased"),
        "{:#?}",
        derived.changes
    );
}

/// A profile chosen by its name in one version is compared with its other version, whatever
/// that one is called (US Core renamed `USCoreLocation` to `USCoreLocationProfile`).
#[test]
fn a_filter_pairs_a_renamed_profile_by_url() {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/borrow/old")).unwrap();
    let new = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
    let (old_pool, new_pool) = Pool::pair(&old, &new);
    for name in ["DerivedObs", "DerivedObservation"] {
        let report = diff(
            "old",
            &old_pool,
            "new",
            &new_pool,
            &Filter {
                profiles: vec![name.into()],
            },
        );
        assert_eq!(report.profiles.len(), 1, "{name}: {:#?}", report.profiles);
        assert_eq!(report.profiles[0].status, Status::Unchanged, "{name}");
    }
}

/// Bases are looked for only where a profile can be: not in core or terminology packages, and
/// not among the definitions already at hand.
#[test]
fn missing_bases_skip_core_terminology_and_known() {
    use fhir_diff::package::{base_dependencies, missing_bases};
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/borrow/old")).unwrap();
    let new = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
    assert_eq!(
        missing_bases([&old.package]),
        ["http://example.org/StructureDefinition/base-obs".to_owned()].into()
    );
    assert!(missing_bases([&new.package]).is_empty());

    let mut package = old.package.clone();
    package.dependencies = [
        ("hl7.fhir.r4.core", "4.0.1"),
        ("hl7.terminology.r4", "7.0.1"),
        ("us.nlm.vsac", "0.11.0"),
        ("hl7.fhir.uv.sdc", "3.0.0"),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_owned(), v.to_owned()))
    .collect();
    assert_eq!(
        base_dependencies(&package).collect::<Vec<_>>(),
        [("hl7.fhir.uv.sdc", "3.0.0")]
    );
}

fn moves() -> Report {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/moves/old")).expect("old package");
    let new = load(&format!("{root}/tests/fixtures/moves/new")).expect("new package");
    diff(
        &old.package.id(),
        &Pool::new(&old),
        &new.package.id(),
        &Pool::new(&new),
        &Filter::default(),
    )
}

#[test]
fn the_only_profile_of_a_type_gone_and_added_is_a_replacement() {
    // US Core 9.0.0: us-core-device took over from us-core-implantable-device.
    let report = moves();
    let device = report
        .profiles
        .iter()
        .find(|p| p.type_name == "Device")
        .expect("one entry for the pair");
    assert_eq!(
        report
            .profiles
            .iter()
            .filter(|p| p.type_name == "Device")
            .count(),
        1
    );
    assert_eq!(device.status, Status::Changed);
    assert_eq!(
        device.replaces.as_deref(),
        Some("http://example.org/StructureDefinition/implant")
    );
    let replaced = change(&report, "profile-replaced", "Device").expect("replacement");
    assert_eq!(replaced.severity, Severity::Breaking);
    // What differs is still compared.
    assert!(change(&report, "must-support-removed", "Device.lotNumber").is_some());
    assert!(change(&report, "profile-removed", "Device").is_none());
}

#[test]
fn an_invariant_that_moved_is_not_new() {
    // US Core 9.0.0: us-core-3 went from Observation to Observation.value[x].
    let report = moves();
    let moved = change(&report, "invariant-moved", "Observation.value").expect("moved");
    assert_eq!(moved.severity, Severity::Info);
    assert!(change(&report, "invariant-added", "Observation.value").is_none());
    assert!(change(&report, "invariant-removed", "Observation").is_none());
}

#[test]
fn a_type_slice_is_new_only_for_a_type_that_was_not_must_support() {
    // US Core 6.1.0 smoking status marks CodeableConcept alone with type-must-support.
    let report = moves();
    let quantity = "Observation.value:valueQuantity";
    assert!(change(&report, "must-support-added", quantity).is_some());
    let concept = "Observation.value:valueCodeableConcept";
    assert!(change(&report, "must-support-added", concept).is_none());
}

#[test]
fn invariant_severity_changes_affect_the_gate_even_after_a_move() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut package = load(&format!("{root}/tests/fixtures/moves/old")).unwrap();
    let strict = Pool::new(&package);
    let smoking = package
        .package
        .definitions
        .iter_mut()
        .find(|d| d.json["id"] == "smoking")
        .unwrap();
    smoking.json["differential"]["element"][0]["constraint"][0]["severity"] =
        serde_json::json!("warning");
    let advisory = Pool::new(&package);
    let filter = Filter::default();
    let raised = diff("old", &advisory, "new", &strict, &filter);
    assert_eq!(raised.worst(), Some(Severity::Breaking));
    let lowered = diff("old", &strict, "new", &advisory, &filter);
    assert_eq!(lowered.worst(), Some(Severity::Info));
    let moved = Pool::new(&load(&format!("{root}/tests/fixtures/moves/new")).unwrap());
    let report = diff("old", &advisory, "new", &moved, &filter);
    let promoted = change(&report, "invariant-promoted", "Observation.value").unwrap();
    assert_eq!(promoted.severity, Severity::Breaking);
}

fn component_package(ordered: bool, rules: &str, exclude: bool) -> fhir_diff::Loaded {
    let root = env!("CARGO_MANIFEST_DIR");

    let mut package = load(&format!("{root}/tests/fixtures/moves/new")).unwrap();
    let profile = package
        .package
        .definitions
        .iter_mut()
        .find(|d| d.json["id"] == "smoking")
        .unwrap();
    profile.json["differential"]["element"] = serde_json::json!([
        {"id":"Observation.component", "path":"Observation.component",
         "slicing":{"discriminator":[{"type":"value","path":"code.text"}],
                    "ordered":ordered, "rules":rules}},
        {"id":"Observation.component:first","path":"Observation.component","sliceName":"first"},
        {"id":"Observation.component:first.code.text","path":"Observation.component.code.text","fixedString":"one"},
        {"id":"Observation.component:second","path":"Observation.component","sliceName":"second"},
        {"id":"Observation.component:second.code.text","path":"Observation.component.code.text","fixedString":"two"}
    ]);
    let elements = &mut profile.json["differential"]["element"];
    if exclude {
        elements.as_array_mut().unwrap().extend([
                serde_json::json!({"id":"Observation.component:banned","path":"Observation.component","sliceName":"banned","min":0,"max":"0"}),
                serde_json::json!({"id":"Observation.component:banned.code.text","path":"Observation.component.code.text","fixedString":"banned"})
            ]);
    }
    package
}

fn component_pool(ordered: bool, rules: &str, exclude: bool) -> Pool {
    Pool::new(&component_package(ordered, rules, exclude))
}

#[test]
fn discriminator_changes_are_reported_but_permutations_are_equivalent() {
    use serde_json::json;

    let pool = |discriminators: serde_json::Value| {
        let mut package = component_package(false, "open", false);
        let smoking = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["id"] == "smoking")
            .unwrap();
        let elements = &mut smoking.json["differential"]["element"];
        elements[0]["slicing"]["discriminator"] = discriminators;
        elements.as_array_mut().unwrap().insert(3,json!({
            "id":"Observation.component:first.dataAbsentReason","path":"Observation.component.dataAbsentReason","max":"0"
        }));
        elements.as_array_mut().unwrap().push(json!({
            "id":"Observation.component:second.dataAbsentReason","path":"Observation.component.dataAbsentReason","min":1
        }));
        Pool::new(&package)
    };
    let code = json!({"type":"value","path":"code.text"});
    let absent = json!({"type":"exists","path":"dataAbsentReason"});
    let before = pool(json!([code]));
    let after = pool(json!([code, absent]));
    let reordered = pool(json!([absent, code]));
    let report = diff("a", &before, "b", &after, &Filter::default());
    let delta = change(
        &report,
        "slicing-discriminator-changed",
        "Observation.component",
    )
    .expect("new discriminator");
    assert_eq!(delta.severity, Severity::Warning);
    assert_eq!(delta.old.as_deref(), Some("value:code.text"));
    assert_eq!(
        delta.new.as_deref(),
        Some("exists:dataAbsentReason, value:code.text")
    );
    assert_eq!(
        diff("a", &after, "b", &reordered, &Filter::default()).worst(),
        None
    );
}

#[test]
fn slice_order_and_the_position_of_unmatched_entries_are_independent() {
    let pool = |ordered, rules| component_pool(ordered, rules, false);
    let open = pool(false, "open");
    let ordered = pool(true, "open");
    let tail = pool(true, "openAtEnd");
    let closed = pool(true, "closed");
    for (a, b, rule, reverse) in [
        (&open, &ordered, "slicing-ordered", "slicing-unordered"),
        (&ordered, &tail, "slicing-open-at-end", "slicing-opened"),
        (&tail, &closed, "slicing-closed", "slicing-opened"),
    ] {
        let report = diff("a", a, "b", b, &Filter::default());
        let c = change(&report, rule, "Observation.component").expect(rule);
        assert_eq!(c.severity, Severity::Breaking);
        let reverse_report = diff("b", b, "a", a, &Filter::default());
        let c = change(&reverse_report, reverse, "Observation.component").expect(reverse);
        assert_eq!(c.severity, Severity::Info);
    }
}

#[test]
fn excluding_an_otherwise_allowed_slice_is_breaking() {
    let pool = |exclude, rules| component_pool(false, rules, exclude);
    let path = "Observation.component:banned";
    let open = pool(false, "open");
    let restricted = pool(true, "open");
    let report = diff("a", &open, "b", &restricted, &Filter::default());
    assert_eq!(
        change(&report, "max-decreased", path)
            .expect("exclusion")
            .severity,
        Severity::Breaking
    );
    assert!(change(&report, "slice-added", path).is_none());
    let relaxed = diff("b", &restricted, "a", &open, &Filter::default());
    assert_eq!(
        change(&relaxed, "max-increased", path)
            .expect("relaxation")
            .severity,
        Severity::Info
    );
    let closed = diff(
        "a",
        &pool(false, "closed"),
        "b",
        &pool(true, "closed"),
        &Filter::default(),
    );
    assert!(change(&closed, "max-decreased", path).is_none());
}

#[test]
fn length_and_integer_bounds_are_distinct_from_cardinality() {
    let root = env!("CARGO_MANIFEST_DIR");
    let pool = |length: Option<i64>, floor: i64, ceiling: i64| {
        let mut package = load(&format!("{root}/tests/fixtures/old")).unwrap();
        let patient = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["name"] == "ExamplePatient")
            .unwrap();
        patient.json["differential"]["element"] = serde_json::json!([
            {"id":"Patient.name.family","path":"Patient.name.family","maxLength":length},
            {"id":"Patient.multipleBirth[x]","path":"Patient.multipleBirth[x]","type":[{"code":"integer"}],"minValueInteger":floor,"maxValueInteger":ceiling}
        ]);
        if length.is_none() {
            patient.json["differential"]["element"][0]
                .as_object_mut()
                .unwrap()
                .remove("maxLength");
        }
        Pool::new(&package)
    };
    let wide = pool(Some(120), 1, 10);
    let narrow = pool(Some(80), 2, 9);
    let no_length = pool(None, 1, 10);
    let added = diff("old", &no_length, "new", &wide, &Filter::default());
    assert_eq!(added.count(Severity::Breaking), 1);
    let removed = diff("old", &wide, "new", &no_length, &Filter::default());
    assert_eq!(removed.worst(), Some(Severity::Info));
    for (a, b, rule, severity) in [
        (&wide, &narrow, "bound-tightened", Severity::Breaking),
        (&narrow, &wide, "bound-relaxed", Severity::Info),
    ] {
        let report = diff("old", a, "new", b, &Filter::default());
        let changes: Vec<_> = report.profiles.iter().flat_map(|p| &p.changes).collect();
        assert_eq!(changes.len(), 3, "{changes:?}");
        assert!(
            changes
                .iter()
                .all(|c| c.rule == rule && c.severity == severity)
        );
        assert!(change(&report, rule, "Patient.name.family").is_some());
    }
}

#[test]
fn borrowed_bounds_apply_before_the_derived_differential() {
    let root = env!("CARGO_MANIFEST_DIR");
    let old = load(&format!("{root}/tests/fixtures/borrow/old")).unwrap();
    let mut new = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
    for d in &mut new.package.definitions {
        let max = if d.json["id"] == "base-obs" { 80 } else { 40 };
        d.json["differential"]["element"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id":"Observation.code.text","path":"Observation.code.text","maxLength":max
            }));
    }
    let (a, b) = Pool::pair(&old, &new);
    let report = diff("old", &a, "new", &b, &Filter::default());
    let bound = change(&report, "bound-tightened", "Observation.code.text").unwrap();
    assert_eq!(bound.old.as_deref(), Some("80"));
    assert_eq!(bound.new.as_deref(), Some("40"));
}

#[test]
fn decimal_bounds_preserve_precision_and_compare_by_value() {
    let pool = |floor: &str, ceiling: &str| {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut package = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
        let base = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["id"] == "base-obs")
            .unwrap();
        let limit = format!(
            r#"{{
            "id":"Observation.value[x].value",
            "path":"Observation.value[x].value",
            "minValueDecimal":{floor},
            "maxValueDecimal":{ceiling}
        }}"#
        );
        base.json["differential"]["element"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::from_str(&limit).unwrap());
        Pool::new(&package)
    };
    let wide = pool("-0.25", "1.000000000000000002");
    let same = pool("-2.50e-1", "1.0000000000000000020");
    let narrow = pool("-0.2", "1.000000000000000001");
    assert_eq!(
        diff("a", &wide, "b", &same, &Filter::default()).worst(),
        None
    );
    let report = diff("a", &wide, "b", &narrow, &Filter::default());
    // Both the base and its derived profile inherit both changes.
    assert_eq!(report.count(Severity::Breaking), 4, "{report:?}");
    assert!(report.profiles.iter().all(|p| {
        p.changes.iter().any(|c| {
            c.rule == "bound-tightened" && c.new.as_deref() == Some("1.000000000000000001")
        })
    }));
    let relaxed = diff("a", &narrow, "b", &wide, &Filter::default());
    assert_eq!(relaxed.count(Severity::Info), 4);
    assert_eq!(relaxed.worst(), Some(Severity::Info));
}

#[test]
fn date_bounds_compare_only_at_unambiguous_precision() {
    let pool = |floor: Option<&str>, ceiling: &str| {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut package = load(&format!("{root}/tests/fixtures/old")).unwrap();
        let patient = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["name"] == "ExamplePatient")
            .unwrap();
        let mut element = serde_json::json!({
            "id":"Patient.birthDate", "path":"Patient.birthDate", "maxValueDate":ceiling
        });
        if let Some(floor) = floor {
            element["minValueDate"] = floor.into();
        }
        patient.json["differential"]["element"] = serde_json::json!([element]);
        Pool::new(&package)
    };
    let compare = |a: &Pool, b: &Pool| diff("a", a, "b", b, &Filter::default());
    let wide = pool(Some("1900"), "2024-03");
    let narrow = pool(Some("1901-01"), "2024-02-29");
    let report = compare(&wide, &narrow);
    assert_eq!(report.count(Severity::Breaking), 2);
    let changes = change(&report, "bound-tightened", "Patient.birthDate").unwrap();
    assert_eq!(changes.new.as_deref(), Some("2024-02-29"));
    assert_eq!(compare(&narrow, &wide).count(Severity::Info), 2);
    assert_eq!(
        compare(&pool(None, "2024-03"), &wide).worst(),
        Some(Severity::Breaking)
    );
    assert_eq!(
        compare(&wide, &pool(Some("1900-01"), "2024-03-20")).worst(),
        None
    );
    assert_eq!(
        compare(&wide, &pool(Some("1900-02-29"), "2024-13")).worst(),
        None
    );
}

#[test]
fn time_bounds_preserve_fractional_seconds() {
    let pool = |ceiling: &str| {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut package = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
        let base = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["id"] == "base-obs")
            .unwrap();
        base.json["differential"]["element"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id":"Observation.value[x]:valueTime", "path":"Observation.value[x]",
                "sliceName":"valueTime","type":[{"code":"time"}],"maxValueTime":ceiling
            }));
        Pool::new(&package)
    };
    let wide = pool("12:00:00.10000000001");
    let narrow = pool("12:00:00.1");
    let report = diff("a", &wide, "b", &narrow, &Filter::default());
    assert_eq!(report.count(Severity::Breaking), 2);
    for time in ["12:00:00.100", "24:00:00", "12:00:00Z", "12:00"] {
        assert_eq!(
            diff("a", &narrow, "b", &pool(time), &Filter::default()).worst(),
            None
        );
    }
}

#[test]
fn timestamp_bounds_compare_instants_across_offsets() {
    let pool = |floor: &str, ceiling: &str| {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut package = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
        let base = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["id"] == "base-obs")
            .unwrap();
        base.json["differential"]["element"].as_array_mut().unwrap().extend([
            serde_json::json!({"id":"Observation.effective[x]", "path":"Observation.effective[x]",
                "type":[{"code":"dateTime"}],"minValueDateTime":floor}),
            serde_json::json!({"id":"Observation.issued","path":"Observation.issued","maxValueInstant":ceiling})
        ]);
        Pool::new(&package)
    };
    let compare = |a: &Pool, b: &Pool| diff("a", a, "b", b, &Filter::default());
    let wide = pool("2023-12-31T23:00:00Z", "2024-03-01T00:00:00.00000000001Z");
    let same = pool(
        "2024-01-01T04:30:00.000+05:30",
        "2024-02-29T10:00:00.000000000010-14:00",
    );
    assert_eq!(compare(&wide, &same).worst(), None);
    let narrow = pool("2023-12-31T22:01:00-01:00", "2024-03-01T00:00:00Z");
    let report = compare(&same, &narrow);
    assert_eq!(report.count(Severity::Breaking), 4);
    assert_eq!(
        change(&report, "bound-tightened", "Observation.effective[x]")
            .unwrap()
            .new
            .as_deref(),
        Some("2023-12-31T22:01:00-01:00")
    );
    assert_eq!(compare(&narrow, &same).count(Severity::Info), 4);
    for (date, instant) in [
        ("2023", "2024-03-01"),
        ("2023-02-29T01:00:00Z", "2024-03-01T01:00:00+14:01"),
        ("2023-12-31T22:00:00", "2024-03-01T24:00:00Z"),
    ] {
        assert_eq!(compare(&wide, &pool(date, instant)).worst(), None);
    }
    assert_eq!(
        compare(
            &pool("2022", "2024-03-01T00:00:00Z"),
            &pool("2023-05", "2024-03-01T00:00:00Z")
        )
        .count(Severity::Breaking),
        2
    );
}

#[test]
fn quantity_bounds_compare_exact_coded_units_only() {
    use serde_json::{Value, json};
    let quantity = |value: &str| {
        json!({
            "value": serde_json::from_str::<Value>(value).unwrap(),
            "system":"http://unitsofmeasure.org", "code":"mg", "unit":"milligrams"
        })
    };
    let pool = |floor: Option<Value>, ceiling: Option<Value>| {
        let root = env!("CARGO_MANIFEST_DIR");
        let mut package = load(&format!("{root}/tests/fixtures/borrow/new")).unwrap();
        let base = package
            .package
            .definitions
            .iter_mut()
            .find(|d| d.json["id"] == "base-obs")
            .unwrap();
        let mut element = json!({"id":"Observation.value[x]","path":"Observation.value[x]",
            "min":1,"type":[{"code":"Quantity"}]});
        if let Some(q) = floor {
            element["minValueQuantity"] = q;
        }
        if let Some(q) = ceiling {
            element["maxValueQuantity"] = q;
        }
        let values = base.json["differential"]["element"].as_array_mut().unwrap();
        *values
            .iter_mut()
            .find(|e| e["id"] == "Observation.value[x]")
            .unwrap() = element;
        Pool::new(&package)
    };
    let compare = |a: &Pool, b: &Pool| diff("a", a, "b", b, &Filter::default());
    let wide = pool(Some(quantity("1")), Some(quantity("2.000000000000000001")));
    let narrow = pool(Some(quantity("1.1")), Some(quantity("2")));
    let report = compare(&wide, &narrow);
    assert_eq!(report.count(Severity::Breaking), 4);
    let bound = change(&report, "bound-tightened", "Observation.value[x]").unwrap();
    assert_eq!(
        bound.old.as_deref(),
        Some("2.000000000000000001 mg (http://unitsofmeasure.org)")
    );
    assert_eq!(compare(&narrow, &wide).count(Severity::Info), 4);
    let unset = pool(None, None);
    assert_eq!(compare(&unset, &wide).count(Severity::Breaking), 4);
    assert_eq!(compare(&wide, &unset).count(Severity::Info), 4);
    let only_min = pool(Some(quantity("1")), None);
    let mut renamed = quantity("1.00");
    renamed["unit"] = json!("mg");
    assert_eq!(compare(&only_min, &pool(Some(renamed), None)).worst(), None);
    for (field, other) in [
        ("code", json!("g")),
        ("code", json!("MG")),
        ("system", json!("https://example.org")),
        ("system", json!("")),
        ("comparator", json!("<")),
        ("value", json!("2")),
    ] {
        let mut changed = quantity("2");
        changed[field] = other;
        assert_eq!(compare(&only_min, &pool(Some(changed), None)).worst(), None);
    }
    let display_only = pool(Some(json!({"value":2,"unit":"mg"})), None);
    assert_eq!(compare(&only_min, &display_only).worst(), None);
    assert_eq!(compare(&unset, &display_only).worst(), None);
}

#[test]
fn unresolved_version_keeps_the_dependency_search_open() {
    use fhir_diff::{Definition, Package, package::missing_bases};
    let base = "https://example.test/base";
    let mut p = Package::default();
    for json in [
        serde_json::json!({"url":base,"version":"2"}),
        serde_json::json!({"baseDefinition":format!("{base}|1")}),
    ] {
        p.definitions.push(Definition {
            file: "source.json".into(),
            json,
        });
    }
    assert!(missing_bases([&p]).contains(&format!("{base}|1")));
    p.definitions[0].json["version"] = serde_json::json!("1");
    assert!(missing_bases([&p]).is_empty());
}
