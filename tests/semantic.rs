use fhir_diff::{
    Severity::{Breaking, Info, Warning},
    Status,
    semantic::{Catalog, Report, diff, read_folder},
};
use serde_json::{Value, json};

fn catalog(resources: &[Value]) -> Catalog {
    let mut side = Catalog::new();
    for resource in resources {
        assert!(side.ingest(resource).unwrap());
    }
    side
}

fn compare(kind: &str, mut old: Value, mut new: Value) -> Report {
    for item in [&mut old, &mut new] {
        item["resourceType"] = kind.into();
        item["url"] = "urn:example".into();
    }
    diff("before", &catalog(&[old]), "after", &catalog(&[new]))
}

#[test]
fn canonical_identity_is_scoped_to_type_and_input() {
    let a = json!({"resourceType":"ValueSet","url":"urn:t","version":"1","compose":{}});
    let b = json!({"resourceType":"ValueSet","url":"urn:t","version":"2","compose":{}});
    let c = json!({"resourceType":"CodeSystem","url":"urn:t","version":"1"});
    let mut old = catalog(&[c.clone(), a.clone()]);
    assert_eq!(old.len(), 2);
    assert!(old.ingest(&b).unwrap_err().contains("versions 1 and 2"));
    assert!(old.ingest(&a).is_err());
    let report = diff("old", &old, "new", &catalog(&[b, c]));
    assert_eq!(report.worst(), None);
    let json = serde_json::to_value(report).unwrap();
    assert_eq!(json["resources"][0]["resource_type"], "CodeSystem");
    assert_eq!(json["resources"][1]["old_version"], "1");
    assert_eq!(json["resources"][1]["new_version"], "2");
}

#[test]
fn unrelated_and_anonymous_resources_do_not_match_by_id() {
    let mut old = Catalog::new();
    assert!(
        !old.ingest(&json!({"resourceType":"Patient","id":"private"}))
            .unwrap()
    );
    assert!(
        !old.ingest(&json!({"resourceType":"CapabilityStatement","id":"private"}))
            .unwrap()
    );
    assert!(old.is_empty());
    let new = catalog(&[json!({"resourceType":"CapabilityStatement","url":"urn:new"})]);
    let report = diff("a", &old, "b", &new);
    assert_eq!(report.resources[0].status, Status::Added);
    assert_eq!(report.notes.len(), 1);
    assert!(!serde_json::to_string(&report).unwrap().contains("private"));
    assert_eq!(diff("b", &new, "a", &old).worst(), Some(Warning));
}

#[test]
fn explicit_value_sets_compare_net_membership_per_system() {
    let a = json!({"system":"urn:s","concept":[{"code":"a"},{"code":"b"}]});
    let b = json!({"system":"urn:s","concept":[{"code":"b","display":"renamed"}]});
    let c = json!({"system":"urn:other","concept":[{"code":"a"}]});
    let old = json!({"compose":{"include":[a,c]}});
    let new = json!({"compose":{"include":[c,a],"exclude":[b]}});
    let report = compare("ValueSet", old, new.clone());
    assert_eq!(report.count(Breaking), 1);
    let change = &report.resources[0].changes[0];
    assert_eq!(change.path, "ValueSet.compose.exclude[urn:s].concept.code");
    assert_eq!(change.old.as_deref(), Some("b"));
    let equivalent = json!({"compose":{"include":[c,{"system":"urn:s","concept":[{"code":"a"}]}]}});
    assert_eq!(compare("ValueSet", new, equivalent).worst(), None);
}

#[test]
fn dynamic_compositions_are_not_assumed_to_be_expansions() {
    let filter = json!({"op":"is-a","property":"concept","value":"a"});
    let other = json!({"op":"=","property":"active","value":"true"});
    let old = json!({"compose":{"include":[{"system":"urn:s","filter":[filter,other]},{"valueSet":["urn:1|1","urn:2"]}]}});
    let mut new = json!({"compose":{"include":[{"valueSet":["urn:2","urn:1|1"]},{"system":"urn:s","filter":[other,filter]}]}});
    assert_eq!(compare("ValueSet", old.clone(), new.clone()).worst(), None);
    new["compose"]["include"][0]["valueSet"][1] = "urn:1|2".into();
    assert_eq!(compare("ValueSet", old, new).worst(), Some(Warning));
    let expansion = json!({"expansion":{"contains":[{"code":"ignored"}]}});
    let report = compare("ValueSet", expansion, json!({}));
    assert_eq!(report.worst(), None);
    assert!(!report.notes.is_empty());
    let versioned = |version: &str| json!({"compose":{"include":[{"system":"urn:s","version":version,"concept":[{"code":"a"}]}]}});
    assert_eq!(
        compare("ValueSet", versioned("1"), versioned("2")).worst(),
        Some(Warning)
    );
}

#[test]
fn complete_and_fragment_code_systems_have_different_removal_risk() {
    let old = json!({"content":"complete","concept":[{"code":"a","concept":[{"code":"b"}]}]});
    let mut new = json!({"content":"complete","concept":[{"code":"a"}]});
    let report = compare("CodeSystem", old.clone(), new.clone());
    assert_eq!(report.count(Breaking), 1);
    assert_eq!(report.resources[0].changes[0].old.as_deref(), Some("b"));
    new["content"] = "fragment".into();
    assert_eq!(
        compare("CodeSystem", old.clone(), new).worst(),
        Some(Warning)
    );
    let moved = json!({"content":"complete","concept":[{"code":"b"},{"code":"a"}]});
    assert_eq!(compare("CodeSystem", old, moved).worst(), Some(Warning));
}

#[test]
fn code_labels_and_case_variants_are_not_breaking_by_default() {
    let old =
        json!({"content":"complete","caseSensitive":false,"concept":[{"code":"a","display":"A"}]});
    let mut new = old.clone();
    new["concept"][0]["display"] = "Changed".into();
    assert_eq!(
        compare("CodeSystem", old.clone(), new.clone()).worst(),
        Some(Info)
    );
    new["concept"][0]["code"] = "A".into();
    assert_eq!(compare("CodeSystem", old, new).count(Breaking), 0);
}

#[test]
fn search_scope_and_syntax_are_separate_from_expression_review() {
    let old = json!({"code":"subject","base":["Observation","Encounter"],"type":"reference","target":["Patient","Group"],"expression":"subject"});
    let mut new = old.clone();
    new["base"] = json!(["Encounter", "Observation"]);
    new["target"] = json!(["Group", "Patient"]);
    assert_eq!(
        compare("SearchParameter", old.clone(), new.clone()).worst(),
        None
    );
    new["expression"] = "subject.resolve()".into();
    new["target"] = Value::Null;
    assert_eq!(
        compare("SearchParameter", old.clone(), new.clone()).worst(),
        Some(Warning)
    );
    new["base"] = json!(["Encounter"]);
    new["target"] = json!(["Patient"]);
    new["type"] = "token".into();
    new["code"] = "subject-id".into();
    let report = compare("SearchParameter", old, new);
    assert_eq!(report.count(Breaking), 4);
    assert_eq!(report.count(Warning), 1);
}

#[test]
fn capability_changes_keep_modes_and_resources_separate() {
    let patient = json!({"type":"Patient","interaction":[{"code":"read"},{"code":"update"}],"operation":[{"name":"everything","definition":"urn:op"}]});
    let old = json!({"format":["json","xml"],"rest":[{"mode":"client","resource":[patient]},{"mode":"server","resource":[patient,{"type":"Observation"}]}]});
    let mut new = json!({"format":["xml","application/fhir+json"],"rest":[{"mode":"server","resource":[{"type":"Observation"},patient]},{"mode":"client","resource":[patient]}]});
    assert_eq!(
        compare("CapabilityStatement", old.clone(), new.clone()).worst(),
        None
    );
    new["rest"][0]["resource"][1]["interaction"] = json!([{"code":"read"}]);
    new["rest"][0]["resource"][1]["operation"] = json!([]);
    let report = compare("CapabilityStatement", old.clone(), new.clone());
    assert_eq!(report.count(Breaking), 2);
    assert!(
        report.resources[0]
            .changes
            .iter()
            .all(|c| c.path.contains("rest[server].resource[Patient]"))
    );
    new["imports"] = json!(["urn:base"]);
    assert_eq!(
        compare("CapabilityStatement", old, new).worst(),
        Some(Warning)
    );
}

#[test]
fn global_search_and_wildcard_includes_can_replace_local_ones() {
    let search = json!({"name":"_id","type":"token"});
    let old = json!({"rest":[{"mode":"server","resource":[{"type":"Patient","searchParam":[search],"searchInclude":["Patient:link"]}]}]});
    let new = json!({"rest":[{"mode":"server","searchParam":[search],"resource":[{"type":"Patient","searchInclude":["Patient:*"]}]}]});
    assert_eq!(compare("CapabilityStatement", old, new).count(Breaking), 0);
}

#[test]
fn folder_and_inner_package_reject_ambiguity_and_skip_generated_content() {
    let base = std::env::temp_dir().join(format!(
        "semantic-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&base).unwrap();
    let dir = base.join("package");
    std::fs::create_dir(&dir).unwrap();
    let old = json!({"resourceType":"ValueSet","url":"urn:s","version":"1","expansion":{"contains":[{"code":"irrelevant"}]},"text":{"div":"narrative"}});
    std::fs::write(dir.join("arbitrary-name.json"), format!("\u{feff}{old}")).unwrap();
    std::fs::write(dir.join(".index.json"), "ignored").unwrap();
    std::fs::write(
        dir.join("example.json"),
        r#"{"resourceType":"Observation","valueDecimal":1.89}"#,
    )
    .unwrap();
    for path in [&base, &dir] {
        let data = read_folder(path).unwrap();
        assert_eq!(data.len(), 1);
        assert!(!format!("{data:?}").contains("irrelevant"));
    }
    std::fs::write(dir.join("duplicate.json"), old.to_string()).unwrap();
    let err = read_folder(&base).unwrap_err();
    std::fs::remove_dir_all(base).unwrap();
    assert!(err.contains("ambiguous ValueSet"));
}

#[test]
fn unverified_case_sensitivity_cannot_prove_a_value_set_loss() {
    let values =
        |code: &str| json!({"compose":{"include":[{"system":"urn:s","concept":[{"code":code}]}]}});
    assert_eq!(
        compare("ValueSet", values("a"), values("A")).worst(),
        Some(Warning)
    );
}

#[test]
fn ambiguous_rest_contracts_do_not_depend_on_array_order() {
    let mut catalog = Catalog::new();
    let capability = json!({"resourceType":"CapabilityStatement","url":"urn:c","rest":[{"mode":"server","searchParam":[{"name":"x","type":"token"},{"name":"x","type":"number"}]}]});
    assert!(
        catalog
            .ingest(&capability)
            .unwrap_err()
            .contains("ambiguous searchParam")
    );
    assert!(catalog.is_empty());
}

#[test]
fn changed_activity_and_search_combination_rules_are_detected() {
    let system = |state: bool| json!({"content":"complete","concept":[{"code":"a","property":[{"code":"inactive","valueBoolean":state}]}]});
    let report = compare("CodeSystem", system(false), system(true));
    assert_eq!(report.worst(), Some(Warning));
    assert_eq!(
        report.resources[0].changes[0].path,
        "CodeSystem.concept[a].property.inactive"
    );
    let search = |allow: bool| json!({"multipleOr":allow,"multipleAnd":allow});
    assert_eq!(
        compare("SearchParameter", search(true), search(false)).count(Breaking),
        2
    );
    assert_eq!(
        compare("SearchParameter", search(false), search(true)).count(Info),
        2
    );
}

fn expectation(code: &str) -> Value {
    json!([{"url":"http://hl7.org/fhir/StructureDefinition/capabilitystatement-expectation","valueCode":code}])
}

#[test]
fn us_core_removes_required_media_but_only_optional_patient_gender() {
    let old = json!({"instantiates":["urn:example"],"rest":[{"mode":"server","resource":[
        {"type":"Media","extension":expectation("SHALL")},
        {"type":"Patient","searchParam":[{"name":"gender","type":"token","extension":expectation("MAY")}],
         "interaction":[{"code":"update","extension":expectation("SHOULD")}]}
    ]}]});
    let mut new = json!({"rest":[{"mode":"server","resource":[{"type":"Patient"}]}]});
    let report = compare("CapabilityStatement", old.clone(), new.clone());
    let changes = &report.resources[0].changes;
    assert_eq!(report.count(Breaking), 1);
    assert!(
        changes
            .iter()
            .any(|c| c.path.ends_with("resource[Media]") && c.severity == Breaking)
    );
    assert!(
        changes
            .iter()
            .any(|c| c.path.ends_with("searchParam[gender]") && c.severity == Warning)
    );
    assert!(
        changes
            .iter()
            .any(|c| c.old.as_deref() == Some("update") && c.severity == Warning)
    );
    new["imports"] = json!(["urn:other"]);
    assert_eq!(compare("CapabilityStatement", old, new).count(Breaking), 0);
}

#[test]
fn weakening_a_required_server_capability_hides_no_loss() {
    let cs = |code: &str| {
        json!({"rest":[{"mode":"server","resource":[{"type":"Patient",
            "interaction":[{"code":"read","extension":expectation(code)}],
            "searchParam":[{"name":"family","extension":expectation(code)}],
            "searchInclude":["Patient:link"],"_searchInclude":[{"extension":expectation(code)}]
        }]}]})
    };
    let report = compare("CapabilityStatement", cs("SHALL"), cs("MAY"));
    assert_eq!(report.count(Breaking), 3);
    assert!(
        report.resources[0]
            .changes
            .iter()
            .all(|c| c.rule == "capability-expectation-changed")
    );
}

#[test]
fn resource_scoped_overrides_and_moved_operations_need_distinct_severities() {
    let global = json!({"name":"_id","type":"token"});
    let operation = json!({"name":"everything","definition":"urn:op"});
    let old = json!({"rest":[{"mode":"server","searchParam":[global],"resource":[{"type":"Patient","operation":[operation]}]}]});
    let new = json!({"rest":[{"mode":"server","searchParam":[global],"operation":[operation],"resource":[{"type":"Patient","searchParam":[{"name":"_id","type":"string"}]}]}]});
    let report = compare("CapabilityStatement", old, new);
    assert_eq!(report.count(Breaking), 1);
    assert!(
        report.resources[0]
            .changes
            .iter()
            .any(|c| c.path.ends_with("searchParam[_id].type") && c.severity == Breaking)
    );
    assert!(report.resources[0].changes.iter().any(|c| {
        c.path.ends_with(".resource[Patient].operation[everything]") && c.severity == Warning
    }));
}

#[test]
fn domain_resource_does_not_cover_all_resource_types() {
    let report = compare(
        "SearchParameter",
        json!({"base":["Binary","Bundle","Parameters","Patient"]}),
        json!({"base":["DomainResource"]}),
    );
    assert_eq!(report.count(Breaking), 3);
}

#[test]
fn canonical_pinning_is_one_change_and_retirement_is_not_silent() {
    let cs = |canonical: &str| json!({"rest":[{"mode":"server","resource":[{"type":"Patient","supportedProfile":[canonical],"searchParam":[{"name":"x","definition":canonical}]}]}]});
    for (old, new, severity) in [("urn:x", "urn:x|1", Info), ("urn:x|1", "urn:x|2", Warning)] {
        let report = compare("CapabilityStatement", cs(old), cs(new));
        assert_eq!(report.count(severity), 2);
        assert!(
            report.resources[0]
                .changes
                .iter()
                .all(|c| c.rule == "capability-pin-changed"
                    && c.old.as_deref() == Some(old)
                    && c.new.as_deref() == Some(new))
        );
    }
    assert_eq!(
        compare(
            "CodeSystem",
            json!({"status":"active"}),
            json!({"status":"retired"})
        )
        .worst(),
        Some(Warning)
    );
}
