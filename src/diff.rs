//! Changes between two versions of a package, profile by profile and element by element, each
//! classified by what it does to existing data and implementations.
//!
//! **Breaking**: an instance valid against the old profile may be invalid against the new one,
//! or an implementer gains an obligation — a profile removed or replaced, `min` up, `max` down,
//! a type or reference target removed, a new mustSupport, a stronger binding, a new or promoted
//! error invariant, a new or changed fixed/pattern value, slicing closed, a required slice added.
//! **Warning**: may break, depending on content the diff does not see — a different value set
//! under a required or extensible binding, a changed invariant expression, a different base, a
//! changed modifier flag, a new warning invariant.
//! **Info**: relaxations and additions that keep old instances valid.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::model::{Bound, Declarations, Node, Pool, Profile, Strength, is_variant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Breaking,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Breaking => "breaking",
        }
    }
}

/// Every rule, with its severity and what it means.
pub const RULES: &[(&str, Severity, &str)] = &[
    (
        "profile-removed",
        Severity::Breaking,
        "A profile or extension definition was removed",
    ),
    (
        "profile-added",
        Severity::Info,
        "A profile or extension definition was added",
    ),
    (
        "profile-replaced",
        Severity::Breaking,
        "A profile gave way to one with another canonical URL: each is the only one of its type removed or added",
    ),
    (
        "base-changed",
        Severity::Warning,
        "The profile is based on a different definition",
    ),
    (
        "bound-tightened",
        Severity::Breaking,
        "A length, numeric, temporal or quantity limit became stricter",
    ),
    (
        "bound-relaxed",
        Severity::Info,
        "A length, numeric, temporal or quantity limit became less restrictive",
    ),
    (
        "min-increased",
        Severity::Breaking,
        "The minimum cardinality went up",
    ),
    (
        "min-decreased",
        Severity::Info,
        "The minimum cardinality went down",
    ),
    (
        "max-decreased",
        Severity::Breaking,
        "The maximum cardinality went down",
    ),
    (
        "max-increased",
        Severity::Info,
        "The maximum cardinality went up",
    ),
    (
        "type-removed",
        Severity::Breaking,
        "A type the element allowed is no longer allowed",
    ),
    (
        "type-added",
        Severity::Info,
        "The element allows another type",
    ),
    (
        "target-removed",
        Severity::Breaking,
        "A reference target type is no longer allowed",
    ),
    (
        "target-narrowed",
        Severity::Warning,
        "A reference target was narrowed to a profile of the same type",
    ),
    (
        "target-added",
        Severity::Info,
        "A reference may point to another profile",
    ),
    (
        "must-support-added",
        Severity::Breaking,
        "The element became mustSupport",
    ),
    (
        "must-support-removed",
        Severity::Info,
        "The element is no longer mustSupport",
    ),
    (
        "binding-stronger",
        Severity::Breaking,
        "The binding became extensible or required, or required from extensible",
    ),
    (
        "binding-stronger-advisory",
        Severity::Info,
        "The binding strength went up but stays advisory (example → preferred)",
    ),
    (
        "binding-weaker",
        Severity::Info,
        "The binding strength went down",
    ),
    (
        "binding-added",
        Severity::Breaking,
        "A required or extensible binding was added",
    ),
    (
        "value-set-changed",
        Severity::Warning,
        "A required or extensible binding names another value set",
    ),
    (
        "invariant-added",
        Severity::Breaking,
        "An error invariant was added",
    ),
    (
        "invariant-warning-added",
        Severity::Warning,
        "A warning invariant was added",
    ),
    (
        "invariant-promoted",
        Severity::Breaking,
        "An advisory invariant became an error",
    ),
    (
        "invariant-demoted",
        Severity::Info,
        "An error invariant became advisory",
    ),
    (
        "invariant-changed",
        Severity::Warning,
        "An invariant's expression changed",
    ),
    (
        "invariant-moved",
        Severity::Info,
        "An invariant moved to another element and says the same from there",
    ),
    (
        "invariant-removed",
        Severity::Info,
        "An invariant was removed",
    ),
    (
        "fixed-added",
        Severity::Breaking,
        "A fixed or pattern value was added",
    ),
    (
        "fixed-changed",
        Severity::Breaking,
        "The fixed or pattern value changed",
    ),
    (
        "fixed-removed",
        Severity::Info,
        "The fixed or pattern value was removed",
    ),
    (
        "extension-profile-changed",
        Severity::Breaking,
        "An extension slice now requires a different profile",
    ),
    (
        "extension-version-changed",
        Severity::Warning,
        "A version pin changed on an extension profile",
    ),
    (
        "extension-profile-relaxed",
        Severity::Info,
        "Additional extension profiles are permitted",
    ),
    (
        "extension-profile-removed",
        Severity::Info,
        "An extension profile restriction was removed",
    ),
    (
        "pattern-tightened",
        Severity::Breaking,
        "A pattern became an exact fixed value",
    ),
    (
        "pattern-relaxed",
        Severity::Info,
        "A fixed value became a pattern",
    ),
    (
        "slice-order-changed",
        Severity::Breaking,
        "The mandatory sequence of named slices changed",
    ),
    (
        "slicing-discriminator-changed",
        Severity::Warning,
        "The criteria for assigning entries to slices changed",
    ),
    (
        "slicing-closed",
        Severity::Breaking,
        "Slicing became closed",
    ),
    (
        "slicing-opened",
        Severity::Info,
        "Slicing rules were relaxed",
    ),
    (
        "slicing-open-at-end",
        Severity::Breaking,
        "Unmatched entries must follow all named slices",
    ),
    (
        "slicing-ordered",
        Severity::Breaking,
        "The declared slice order became mandatory",
    ),
    (
        "slicing-unordered",
        Severity::Info,
        "The declared slice order became optional",
    ),
    ("slice-added", Severity::Info, "An optional slice was added"),
    ("slice-removed", Severity::Warning, "A slice was removed"),
    (
        "modifier-changed",
        Severity::Warning,
        "The isModifier flag changed",
    ),
];

pub fn severity_of(rule: &str) -> Severity {
    RULES
        .iter()
        .find(|(id, _, _)| *id == rule)
        .map_or(Severity::Info, |(_, severity, _)| *severity)
}

/// One change.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Change {
    pub rule: &'static str,
    pub severity: Severity,
    /// Element path, slices written `:name` (`Patient.identifier:mrn.system`).
    pub path: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Added,
    Removed,
    Changed,
    Unchanged,
}

/// The changes of one profile.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileDiff {
    pub url: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub type_name: String,
    pub status: Status,
    /// Canonical URL of the profile this one took over from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_version: Option<String>,
    /// File in the new package (the old one for a removed profile).
    pub file: String,
    pub changes: Vec<Change>,
}

impl ProfileDiff {
    pub fn worst(&self) -> Option<Severity> {
        self.changes.iter().map(|c| c.severity).max()
    }
}

/// The diff of two packages.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub old: String,
    pub new: String,
    pub profiles: Vec<ProfileDiff>,
    /// Definitions that could not be read, and bases that were missing or taken from the other
    /// package.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl Report {
    pub fn count(&self, severity: Severity) -> usize {
        self.profiles
            .iter()
            .flat_map(|p| &p.changes)
            .filter(|c| c.severity == severity)
            .count()
    }

    pub fn worst(&self) -> Option<Severity> {
        self.profiles.iter().filter_map(ProfileDiff::worst).max()
    }
}

/// Which profiles to compare.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// URLs or names; empty compares all.
    pub profiles: Vec<String>,
}

impl Filter {
    fn admits(&self, profile: &Profile) -> bool {
        self.profiles.is_empty()
            || self
                .profiles
                .iter()
                .any(|p| p == &profile.url || p == &profile.name)
    }
}

/// Compare the profiles of two pools.
pub fn diff(old_id: &str, old: &Pool, new_id: &str, new: &Pool, filter: &Filter) -> Report {
    let (old_all, new_all) = (old.profiles(), new.profiles());
    // A profile is chosen on either side: renamed between versions (US Core `USCoreLocation` →
    // `USCoreLocationProfile`), its canonical URL still pairs the two.
    let chosen: BTreeSet<String> = old_all
        .iter()
        .chain(&new_all)
        .filter(|p| filter.admits(p))
        .filter(|p| {
            !old.duplicate_profiles.contains(&p.url) && !new.duplicate_profiles.contains(&p.url)
        })
        .map(|p| p.url.clone())
        .collect();
    let keep = |profiles: Vec<Profile>| -> BTreeMap<String, Profile> {
        profiles
            .into_iter()
            .filter(|p| chosen.contains(&p.url))
            .map(|p| (p.url.clone(), p))
            .collect()
    };
    let (old_profiles, new_profiles) = (keep(old_all), keep(new_all));
    let urls: BTreeSet<&String> = old_profiles.keys().chain(new_profiles.keys()).collect();
    let replacements = replacements(&old_profiles, &new_profiles);
    let replaced: BTreeSet<&String> = replacements.values().collect();
    let mut profiles = Vec::new();
    for url in urls {
        if replaced.contains(url) {
            continue;
        }
        let predecessor = replacements
            .get(url)
            .and_then(|previous| old_profiles.get(previous));
        let entry = match (predecessor.or(old_profiles.get(url)), new_profiles.get(url)) {
            (Some(o), Some(n)) => {
                let mut changes = Vec::new();
                if o.url != n.url {
                    changes.push(change(
                        "profile-replaced",
                        &n.type_name,
                        &format!("Takes over from {}", o.url),
                        Some(o.url.clone()),
                        Some(n.url.clone()),
                    ));
                }
                if o.base != n.base {
                    changes.push(change(
                        "base-changed",
                        &n.type_name,
                        "The profile is based on another definition",
                        o.base.clone(),
                        n.base.clone(),
                    ));
                }
                compare_bounds(old, &o.url, new, &n.url, &mut changes);
                let mut walker = Walker {
                    old,
                    new,
                    before: old.declarations(&o.url),
                    after: new.declarations(&n.url),
                    changes: &mut changes,
                    invariants_added: Vec::new(),
                    invariants_removed: Vec::new(),
                };
                walker.node(&n.type_name, &n.type_name, &o.tree, &n.tree);
                let (added, removed) = (walker.invariants_added, walker.invariants_removed);
                fold_moved_invariants(&mut changes, &added, &removed);
                ProfileDiff {
                    url: url.clone(),
                    name: n.name.clone(),
                    title: n.title.clone(),
                    type_name: n.type_name.clone(),
                    status: if changes.is_empty() {
                        Status::Unchanged
                    } else {
                        Status::Changed
                    },
                    replaces: (o.url != n.url).then(|| o.url.clone()),
                    old_version: o.version.clone(),
                    new_version: n.version.clone(),
                    file: n.file.clone(),
                    changes,
                }
            }
            (Some(o), None) => ProfileDiff {
                url: url.clone(),
                name: o.name.clone(),
                title: o.title.clone(),
                type_name: o.type_name.clone(),
                status: Status::Removed,
                replaces: None,
                old_version: o.version.clone(),
                new_version: None,
                file: o.file.clone(),
                changes: vec![change(
                    "profile-removed",
                    &o.type_name,
                    "The profile is not in the new package",
                    Some(url.clone()),
                    None,
                )],
            },
            (None, Some(n)) => ProfileDiff {
                url: url.clone(),
                name: n.name.clone(),
                title: n.title.clone(),
                type_name: n.type_name.clone(),
                status: Status::Added,
                replaces: None,
                old_version: None,
                new_version: n.version.clone(),
                file: n.file.clone(),
                changes: vec![change(
                    "profile-added",
                    &n.type_name,
                    "The profile is new",
                    None,
                    Some(url.clone()),
                )],
            },
            (None, None) => continue,
        };
        profiles.push(entry);
    }
    let notes = old
        .skipped
        .iter()
        .map(|(file, reason)| format!("{old_id}: {file}: {reason}"))
        .chain(
            new.skipped
                .iter()
                .map(|(file, reason)| format!("{new_id}: {file}: {reason}")),
        )
        .chain(
            old.missing
                .borrow()
                .iter()
                .map(|base| format!("{old_id}: {}", old.unavailable(base))),
        )
        .chain(
            new.missing
                .borrow()
                .iter()
                .map(|base| format!("{new_id}: {}", new.unavailable(base))),
        )
        .chain(old.borrowed.iter().map(|base| {
            format!("{old_id}: base {base} is in no listed dependency; taken from {new_id}'s")
        }))
        .chain(new.borrowed.iter().map(|base| {
            format!("{new_id}: base {base} is in no listed dependency; taken from {old_id}'s")
        }))
        .collect();
    Report {
        old: old_id.to_owned(),
        new: new_id.to_owned(),
        profiles,
        notes,
    }
}

/// Profiles that took over from another under a new canonical URL, new URL to old. A package
/// says nothing about this, so the pair is inferred, and only where it leaves no choice: the one
/// profile of a type removed and the one added. Extensions are left out, since two of them on
/// the same type say nothing about each other.
fn replacements(
    old: &BTreeMap<String, Profile>,
    new: &BTreeMap<String, Profile>,
) -> BTreeMap<String, String> {
    let only_here = |side: &'_ BTreeMap<String, Profile>, other: &BTreeMap<String, Profile>| {
        let mut by_type: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for profile in side.values() {
            if !other.contains_key(&profile.url) && profile.type_name != "Extension" {
                by_type
                    .entry(profile.type_name.clone())
                    .or_default()
                    .push(profile.url.clone());
            }
        }
        by_type
    };
    let (removed, added) = (only_here(old, new), only_here(new, old));
    removed
        .iter()
        .filter_map(
            |(type_name, urls)| match (urls.as_slice(), added.get(type_name)?.as_slice()) {
                ([previous], [next]) => Some((next.clone(), previous.clone())),
                _ => None,
            },
        )
        .collect()
}

/// An invariant found on one element and gone from another.
struct InvariantSite {
    key: String,
    severity: String,
    /// Its change in the profile's list.
    index: usize,
}

fn severity_transition(old: &str, new: &str) -> Option<&'static str> {
    match (old == "error", new == "error") {
        (false, true) => Some("invariant-promoted"),
        (true, false) => Some("invariant-demoted"),
        _ => None,
    }
}

/// An invariant that left one element and arrived on another is one change, not a removal and
/// an addition.
fn fold_moved_invariants(
    changes: &mut Vec<Change>,
    added: &[InvariantSite],
    removed: &[InvariantSite],
) {
    let mut folded = BTreeSet::new();
    for site in added {
        // Keys can repeat on sibling slices. Arbitrary pairing would hide a
        // newly introduced error behind an unrelated removal.
        let mut origins = removed.iter().filter(|r| r.key == site.key);
        let Some(from) = origins.next() else {
            continue;
        };
        if origins.next().is_some() || added.iter().filter(|a| a.key == site.key).count() != 1 {
            continue;
        }
        let origin = changes[from.index].clone();
        let (old_expression, arrival) = (origin.old.unwrap_or_default(), &mut changes[site.index]);
        let new_expression = arrival.new.clone().unwrap_or_default();
        let same = same_after_move(
            &origin.path,
            &old_expression,
            &arrival.path,
            &new_expression,
        );
        let (rule, message) =
            if let Some(rule) = severity_transition(&from.severity, &site.severity) {
                (
                    rule,
                    format!(
                        "Invariant {} moved from {} ({} → {})",
                        site.key, origin.path, from.severity, site.severity
                    ),
                )
            } else if same {
                (
                    "invariant-moved",
                    format!("Invariant {} moved from {}", site.key, origin.path),
                )
            } else {
                (
                    "invariant-changed",
                    format!(
                        "Invariant {} moved from {} and changed",
                        site.key, origin.path
                    ),
                )
            };
        if !same && severity_transition(&from.severity, &site.severity).is_some() {
            let extra = change(
                "invariant-changed",
                &arrival.path,
                &format!(
                    "Invariant {} moved from {} and changed",
                    site.key, origin.path
                ),
                Some(old_expression.clone()),
                Some(new_expression),
            );
            changes.push(extra);
        }
        let arrival = &mut changes[site.index];
        arrival.rule = rule;
        arrival.severity = severity_of(rule);
        arrival.message = message;
        arrival.old = Some(old_expression);
        folded.insert(from.index);
    }
    let mut index = 0;
    changes.retain(|_| {
        index += 1;
        !folded.contains(&(index - 1))
    });
}

/// Whether two expressions say the same from their own elements: `value.ofType(Quantity)` on
/// `Observation` is `ofType(Quantity)` on `Observation.value`.
fn same_after_move(from: &str, old: &str, to: &str, new: &str) -> bool {
    let shifted = |expression: &str, path: &str, other: &str| {
        let relative = relative_to(expression, path);
        relative != expression && relative == other
    };
    match (to.strip_prefix(from), from.strip_prefix(to)) {
        (Some(tail), _) if tail.starts_with('.') => shifted(old, &tail[1..], new),
        (_, Some(tail)) if tail.starts_with('.') => shifted(new, &tail[1..], old),
        _ => false,
    }
}

/// Only shorten a path at a token boundary in the outer evaluation context.
/// Inside a function like where() the focus may already have changed.
fn relative_to(expression: &str, element: &str) -> String {
    let prefix = format!("{element}.");
    let mut out = String::with_capacity(expression.len());
    let mut text = expression;
    let mut depth = 0usize;
    let mut quote = None;
    while let Some(ch) = text.chars().next() {
        if let Some(delimiter) = quote {
            out.push(ch);
            text = &text[ch.len_utf8()..];
            if ch == '\\'
                && let Some(escaped) = text.chars().next()
            {
                out.push(escaped);
                text = &text[escaped.len_utf8()..];
            } else if ch == delimiter {
                quote = None;
            }
            continue;
        }
        if text.starts_with("//") || text.starts_with("/*") {
            // Avoid inferring equivalence across comments.
            return expression.to_owned();
        }
        match ch {
            '\'' | '`' => quote = Some(ch),
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0
            && text.starts_with(&prefix)
            && !out
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '%' | '$'))
            && !out.trim_end().ends_with('.')
        {
            text = &text[prefix.len()..];
        } else {
            out.push(ch);
            text = &text[ch.len_utf8()..];
        }
    }
    out
}

fn change(
    rule: &'static str,
    path: &str,
    message: &str,
    old: Option<String>,
    new: Option<String>,
) -> Change {
    Change {
        rule,
        severity: severity_of(rule),
        path: path.to_owned(),
        message: message.to_owned(),
        old,
        new,
    }
}

// With arbitrary-precision JSON, equality of two Number tokens is lexical.
// Preserve numeric equality in nested fixed and pattern values as well.
fn same_pattern(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use bigdecimal::BigDecimal;
    use serde_json::Value;
    match (a, b) {
        (Value::Number(x), Value::Number(y)) if x != y => {
            matches!((x.as_str().parse::<BigDecimal>(), y.as_str().parse::<BigDecimal>()), (Ok(a), Ok(b)) if a == b)
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same_pattern(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| same_pattern(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn nested_pattern_numbers_compare_by_value() {
    let parse = |s| serde_json::from_str(s).unwrap();
    let value = parse(r#"{"values":[1.00,0.001]}"#);
    assert!(same_pattern(&value, &parse(r#"{"values":[1.0,1e-3]}"#)));
    assert!(!same_pattern(
        &value,
        &parse(r#"{"values":[1.000000000000000001,1e-3]}"#)
    ));
    assert!(!same_pattern(&value, &parse(r#"{"values":["1",1e-3]}"#)));
}

fn compare_bounds(old: &Pool, old_url: &str, new: &Pool, new_url: &str, changes: &mut Vec<Change>) {
    let before = old.effective_bounds(old_url);
    let after = new.effective_bounds(new_url);
    for key @ (path, field) in before
        .keys()
        .chain(after.keys())
        .copied()
        .collect::<BTreeSet<_>>()
    {
        let from = before.get(&key).copied();
        let to = after.get(&key).copied();
        let tighter = match (from, to) {
            (Some(Bound::Invalid), _) | (_, Some(Bound::Invalid)) => continue,
            (Some(a), Some(b)) => match b.compare(a) {
                None | Some(std::cmp::Ordering::Equal) => continue,
                Some(order) => order.is_gt() == field.starts_with("min"),
            },
            _ => to.is_some(),
        };
        let from = from.map(Bound::text);
        let to = to.map(Bound::text);
        changes.push(change(
            if tighter {
                "bound-tightened"
            } else {
                "bound-relaxed"
            },
            path,
            &format!(
                "{field} {} → {}",
                from.as_deref().unwrap_or("unset"),
                to.as_deref().unwrap_or("unset")
            ),
            from,
            to,
        ));
    }
}

fn cardinality(max: Option<u32>) -> String {
    max.map_or_else(|| "*".to_owned(), |m| m.to_string())
}

struct Walker<'a> {
    old: &'a Pool,
    new: &'a Pool,
    before: Declarations,
    after: Declarations,
    changes: &'a mut Vec<Change>,
    invariants_added: Vec<InvariantSite>,
    invariants_removed: Vec<InvariantSite>,
}

impl Walker<'_> {
    fn push(
        &mut self,
        rule: &'static str,
        path: &str,
        message: String,
        old: Option<String>,
        new: Option<String>,
    ) {
        self.changes.push(Change {
            rule,
            severity: severity_of(rule),
            path: path.to_owned(),
            message,
            old,
            new,
        });
    }

    /// Compare two versions of one element; `type_name` is the element's own type, for
    /// looking up children only one version constrains.
    fn node(&mut self, path: &str, type_name: &str, old: &Node, new: &Node) {
        self.element(path, type_name, old, new, false, &BTreeMap::new());
    }

    /// Compare an element; a choice `variant` (`valueQuantity`) repeats what its choice
    /// element says about cardinality, flags, invariants and type slices, so only its own
    /// binding, value and children are compared. `old_siblings` are the elements next to `old`,
    /// where a choice keeps its variants.
    fn element(
        &mut self,
        path: &str,
        type_name: &str,
        old: &Node,
        new: &Node,
        variant: bool,
        old_siblings: &BTreeMap<String, Node>,
    ) {
        if !variant {
            self.cardinality(path, old, new);
            self.types(path, old, new);
            self.flags(path, old, new);
            self.constraints(path, old, new);
            self.slicing(path, old, new);
        }
        if old.extension_url.is_some() || new.extension_url.is_some() {
            self.extensions(path, old, new);
        }
        self.binding(path, old, new);
        self.pattern(path, old, new);

        let names: BTreeSet<&String> = old.children.keys().chain(new.children.keys()).collect();
        for name in names {
            let child_path = format!("{path}.{name}");
            let (o, n) = (old.children.get(name), new.children.get(name));
            let child_type = n
                .or(o)
                .and_then(|c| (c.types.len() == 1).then(|| c.types.iter().next().cloned()))
                .flatten()
                .unwrap_or_default();
            let variant = is_variant(&new.children, name) || is_variant(&old.children, name);
            match (o, n) {
                (Some(o), Some(n)) => {
                    if variant && choice_settled(old, new, name) {
                        self.flags(&child_path, o, n);
                    }
                    self.element(&child_path, &child_type, o, n, variant, &old.children);
                }
                (Some(o), None) => {
                    let base = self.base(type_name, name, o);
                    self.element(&child_path, &child_type, o, &base, variant, &old.children);
                }
                (None, Some(n)) => {
                    let base = self.base(type_name, name, n);
                    self.element(&child_path, &child_type, &base, n, variant, &old.children);
                }
                (None, None) => {}
            }
        }

        if variant {
            return;
        }
        // A new 0..0 slice excludes values previously admitted as unmatched.
        // Closed slicing and an excluded parent already forbid those values.
        let admits_unmatched = |node: &Node| {
            node.max != Some(0) && node.slicing.as_ref().is_none_or(|s| s.rules != "closed")
        };
        let slices: BTreeSet<&String> = old.slices.keys().chain(new.slices.keys()).collect();
        for slice in slices {
            let slice_path = format!("{path}:{slice}");
            match (old.slices.get(slice), new.slices.get(slice)) {
                (Some(o), Some(n)) => self.node(&slice_path, type_name, o, n),
                (None, Some(n)) if n.max == Some(0) => {
                    if admits_unmatched(old) {
                        self.push(
                            "max-decreased",
                            &slice_path,
                            format!("Slice {slice} is now prohibited"),
                            None,
                            Some("0".into()),
                        );
                    }
                }
                (Some(o), None) if o.max == Some(0) => {
                    if admits_unmatched(new) {
                        self.push(
                            "max-increased",
                            &slice_path,
                            format!("Slice {slice} is no longer prohibited"),
                            Some("0".into()),
                            None,
                        );
                    }
                }
                (Some(_), None) => self.push(
                    "slice-removed",
                    &slice_path,
                    format!("Slice {slice} was removed"),
                    Some(slice.clone()),
                    None,
                ),
                (None, Some(n)) => {
                    if n.min > 0 {
                        self.push(
                            "min-increased",
                            &slice_path,
                            format!("Required slice {slice} was added (min {})", n.min),
                            Some("0".into()),
                            Some(n.min.to_string()),
                        );
                    } else {
                        self.push(
                            "slice-added",
                            &slice_path,
                            format!("Optional slice {slice} was added"),
                            None,
                            Some(slice.clone()),
                        );
                    }
                    // A type slice of a choice asks for nothing new when that type already was
                    // mustSupport.
                    let supported = old_siblings.get(slice).is_some_and(|v| v.must_support);
                    if n.must_support && !supported {
                        self.push(
                            "must-support-added",
                            &slice_path,
                            format!("New slice {slice} is mustSupport"),
                            None,
                            Some("true".into()),
                        );
                    }
                }
                (None, None) => {}
            }
        }
    }

    /// What an element only one version constrains is in the other: its core definition,
    /// else the same element without constraints.
    fn base(&self, type_name: &str, name: &str, present: &Node) -> Node {
        let core = self
            .new
            .base_node(type_name, name)
            .or_else(|| self.old.base_node(type_name, name));
        match core {
            Some(mut base) => {
                // The core definition has no nested constraints of its own here.
                base.children.clear();
                base
            }
            // Not a core element (a backbone child, a logical model): compare the
            // constraints alone, keeping the element's shape.
            None => Node {
                types: present.types.clone(),
                max: present.max,
                targets: present.targets.clone(),
                ..Node::unconstrained()
            },
        }
    }

    fn cardinality(&mut self, path: &str, old: &Node, new: &Node) {
        if new.min > old.min {
            self.push(
                "min-increased",
                path,
                format!("min {} → {}", old.min, new.min),
                Some(old.min.to_string()),
                Some(new.min.to_string()),
            );
        } else if new.min < old.min {
            self.push(
                "min-decreased",
                path,
                format!("min {} → {}", old.min, new.min),
                Some(old.min.to_string()),
                Some(new.min.to_string()),
            );
        }
        let narrower = match (old.max, new.max) {
            (None, Some(_)) => Some(true),
            (Some(_), None) => Some(false),
            (Some(a), Some(b)) if b < a => Some(true),
            (Some(a), Some(b)) if b > a => Some(false),
            _ => None,
        };
        if let Some(narrower) = narrower {
            self.push(
                if narrower {
                    "max-decreased"
                } else {
                    "max-increased"
                },
                path,
                format!("max {} → {}", cardinality(old.max), cardinality(new.max)),
                Some(cardinality(old.max)),
                Some(cardinality(new.max)),
            );
        }
    }

    fn types(&mut self, path: &str, old: &Node, new: &Node) {
        // A node that names no type allows its base's types.
        if !old.types.is_empty() && !new.types.is_empty() {
            for removed in old.types.difference(&new.types) {
                self.push(
                    "type-removed",
                    path,
                    format!("Type {removed} is no longer allowed"),
                    Some(removed.clone()),
                    None,
                );
            }
            for added in new.types.difference(&old.types) {
                self.push(
                    "type-added",
                    path,
                    format!("Type {added} is allowed"),
                    None,
                    Some(added.clone()),
                );
            }
        }
        if old.targets.is_empty() && !new.targets.is_empty() {
            self.push(
                "target-removed",
                path,
                format!("References are restricted to {}", join(&new.targets)),
                None,
                Some(join(&new.targets)),
            );
        } else if !new.targets.is_empty() {
            let mut added: Vec<&String> = new.targets.difference(&old.targets).collect();
            for removed in old.targets.difference(&new.targets) {
                let removed_type = self.old.type_of(removed);
                // `Patient` → `us-core-patient`: the same type, now with a profile.
                let narrowed = added
                    .iter()
                    .position(|a| removed_type.is_some() && self.new.type_of(a) == removed_type);
                match narrowed {
                    Some(index) => {
                        let to = added.remove(index);
                        self.push(
                            "target-narrowed",
                            path,
                            format!("Target {removed} narrowed to {to}"),
                            Some(removed.clone()),
                            Some(to.clone()),
                        );
                    }
                    None => self.push(
                        "target-removed",
                        path,
                        format!("Target {removed} is no longer allowed"),
                        Some(removed.clone()),
                        None,
                    ),
                }
            }
            for added in added {
                self.push(
                    "target-added",
                    path,
                    format!("Target {added} is allowed"),
                    None,
                    Some(added.clone()),
                );
            }
        }
    }

    fn flags(&mut self, path: &str, old: &Node, new: &Node) {
        match (old.must_support, new.must_support) {
            (false, true) => self.push(
                "must-support-added",
                path,
                "Became mustSupport".into(),
                Some("false".into()),
                Some("true".into()),
            ),
            (true, false) => self.push(
                "must-support-removed",
                path,
                "No longer mustSupport".into(),
                Some("true".into()),
                Some("false".into()),
            ),
            _ => {}
        }
        // Profiles cannot change isModifier on an element; an extension definition can
        // (its root): compare it there only.
        if !path.contains('.') && old.is_modifier != new.is_modifier {
            self.push(
                "modifier-changed",
                path,
                format!("isModifier {} → {}", old.is_modifier, new.is_modifier),
                Some(old.is_modifier.to_string()),
                Some(new.is_modifier.to_string()),
            );
        }
    }

    fn extensions(&mut self, path: &str, old: &Node, new: &Node) {
        let profiles = |declarations: &Declarations, node: &Node| {
            declarations
                .extensions
                .get(path)
                .cloned()
                .unwrap_or_else(|| node.extension_url.iter().cloned().collect())
        };
        let from = profiles(&self.before, old);
        let to = profiles(&self.after, new);
        if from == to {
            return;
        }
        let canonical = |profiles: &BTreeSet<String>| {
            profiles
                .iter()
                .map(|url| url.split('|').next().unwrap_or(url).to_owned())
                .collect::<BTreeSet<_>>()
        };
        let rule = if to.is_empty() {
            "extension-profile-removed"
        } else if canonical(&from) == canonical(&to) {
            "extension-version-changed"
        } else if !from.is_empty() && from.is_subset(&to) {
            "extension-profile-relaxed"
        } else {
            "extension-profile-changed"
        };
        let before = (!from.is_empty()).then(|| join(&from));
        let after = (!to.is_empty()).then(|| join(&to));
        self.push(
            rule,
            path,
            format!(
                "Extension profile {} → {}",
                before.as_deref().unwrap_or("unrestricted"),
                after.as_deref().unwrap_or("unrestricted")
            ),
            before,
            after,
        );
    }

    fn binding(&mut self, path: &str, old: &Node, new: &Node) {
        let describe = |b: &crate::model::Binding| {
            format!(
                "{} {}",
                b.strength.as_str(),
                b.value_set.as_deref().unwrap_or("(no value set)")
            )
        };
        match (&old.binding, &new.binding) {
            (None, Some(n)) if n.strength >= Strength::Extensible => {
                self.push(
                    "binding-added",
                    path,
                    format!("Bound {}", describe(n)),
                    None,
                    Some(describe(n)),
                );
            }
            (Some(o), Some(n)) => {
                if n.strength > o.strength {
                    // Only an extensible or required binding can make existing data invalid.
                    let rule = if n.strength >= Strength::Extensible {
                        "binding-stronger"
                    } else {
                        "binding-stronger-advisory"
                    };
                    self.push(
                        rule,
                        path,
                        format!("{} → {}", o.strength.as_str(), n.strength.as_str()),
                        Some(describe(o)),
                        Some(describe(n)),
                    );
                } else if n.strength < o.strength {
                    self.push(
                        "binding-weaker",
                        path,
                        format!("{} → {}", o.strength.as_str(), n.strength.as_str()),
                        Some(describe(o)),
                        Some(describe(n)),
                    );
                }
                let plain = |vs: &Option<String>| {
                    vs.as_deref()
                        .map(|v| v.split('|').next().unwrap_or(v).to_owned())
                };
                if plain(&o.value_set) != plain(&n.value_set) && n.strength >= Strength::Extensible
                {
                    self.push(
                        "value-set-changed",
                        path,
                        format!(
                            "Value set {} → {}",
                            o.value_set.as_deref().unwrap_or("-"),
                            n.value_set.as_deref().unwrap_or("-")
                        ),
                        o.value_set.clone(),
                        n.value_set.clone(),
                    );
                }
            }
            _ => {}
        }
    }

    fn constraints(&mut self, path: &str, old: &Node, new: &Node) {
        for (key, constraint) in &new.constraints {
            match old.constraints.get(key) {
                None => {
                    let rule = if constraint.severity == "error" {
                        "invariant-added"
                    } else {
                        "invariant-warning-added"
                    };
                    self.invariants_added.push(InvariantSite {
                        key: key.clone(),
                        severity: constraint.severity.clone(),
                        index: self.changes.len(),
                    });
                    self.push(
                        rule,
                        path,
                        format!("Invariant {key}: {}", constraint.human),
                        None,
                        Some(constraint.expression.clone()),
                    );
                }
                Some(previous) => {
                    if let Some(rule) =
                        severity_transition(&previous.severity, &constraint.severity)
                    {
                        self.push(
                            rule,
                            path,
                            format!(
                                "Invariant {key} ({} → {})",
                                previous.severity, constraint.severity
                            ),
                            Some(previous.severity.clone()),
                            Some(constraint.severity.clone()),
                        );
                    }
                    if previous.expression != constraint.expression {
                        self.push(
                            "invariant-changed",
                            path,
                            format!("Invariant {key} changed"),
                            Some(previous.expression.clone()),
                            Some(constraint.expression.clone()),
                        );
                    }
                }
            }
        }
        for (key, constraint) in &old.constraints {
            if !new.constraints.contains_key(key) {
                self.invariants_removed.push(InvariantSite {
                    key: key.clone(),
                    severity: constraint.severity.clone(),
                    index: self.changes.len(),
                });
                self.push(
                    "invariant-removed",
                    path,
                    format!("Invariant {key} was removed"),
                    Some(constraint.expression.clone()),
                    None,
                );
            }
        }
    }

    fn pattern(&mut self, path: &str, old: &Node, new: &Node) {
        let text = |v: &serde_json::Value| v.to_string();
        match (&old.pattern, &new.pattern) {
            (None, Some(n)) => self.push(
                "fixed-added",
                path,
                format!("Fixed/pattern {}", text(n)),
                None,
                Some(text(n)),
            ),
            (Some(o), None) => self.push(
                "fixed-removed",
                path,
                "Fixed/pattern value removed".into(),
                Some(text(o)),
                None,
            ),
            (Some(o), Some(n)) if same_pattern(o, n) => {
                if let (Some(&before), Some(&after)) =
                    (self.before.exact.get(path), self.after.exact.get(path))
                    && before != after
                {
                    let (rule, old, new) = if after {
                        ("pattern-tightened", "pattern", "fixed")
                    } else {
                        ("pattern-relaxed", "fixed", "pattern")
                    };
                    self.push(
                        rule,
                        path,
                        format!("{old} → {new} for {}", text(n)),
                        Some(old.into()),
                        Some(new.into()),
                    );
                }
            }
            (Some(o), Some(n)) => self.push(
                "fixed-changed",
                path,
                "Fixed/pattern value changed".into(),
                Some(text(o)),
                Some(text(n)),
            ),
            _ => {}
        }
    }

    fn slicing(&mut self, path: &str, old: &Node, new: &Node) {
        // Compound discriminators are a conjunction, regardless of their order.
        if let (Some(before), Some(after)) = (&old.slicing, &new.slicing)
            && before.discriminators != after.discriminators
        {
            let from = before
                .discriminators
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>();
            let to = after
                .discriminators
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>();
            if from != to {
                let (from, to) = (join(&from), join(&to));
                self.push(
                    "slicing-discriminator-changed",
                    path,
                    format!("Slice discriminators {from} → {to}"),
                    Some(from),
                    Some(to),
                );
            }
        }

        let ordered = |node: &Node| node.slicing.as_ref().is_some_and(|s| s.ordered);
        let (before, after) = (ordered(old), ordered(new));
        if before
            && after
            && let (Some(left), Some(right)) =
                (self.before.order.get(path), self.after.order.get(path))
        {
            let common = |names: &[String]| {
                names
                    .iter()
                    .filter(|name| old.slices.contains_key(*name) && new.slices.contains_key(*name))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let (from, to) = (common(left), common(right));
            if from != to && from.len() > 1 && from.len() == to.len() {
                self.push(
                    "slice-order-changed",
                    path,
                    format!(
                        "Mandatory slice order {} → {}",
                        from.join(", "),
                        to.join(", ")
                    ),
                    Some(from.join(", ")),
                    Some(to.join(", ")),
                );
            }
        }
        if before != after {
            self.push(
                if after {
                    "slicing-ordered"
                } else {
                    "slicing-unordered"
                },
                path,
                format!("Slice order required: {before} → {after}"),
                Some(before.to_string()),
                Some(after.to_string()),
            );
        }

        // Slice order governs named slices. The rules independently restrict
        // where unmatched entries can appear, or forbid them altogether.
        let from = old.slicing.as_ref().map(|s| s.rules.as_str());
        let to = new.slicing.as_ref().map(|s| s.rules.as_str());
        let rule = match (from, to) {
            (Some("closed"), Some("open" | "openAtEnd") | None)
            | (Some("openAtEnd"), Some("open") | None) => "slicing-opened",
            (Some("open") | None, Some("openAtEnd")) => "slicing-open-at-end",
            (o, Some("closed")) if o != Some("closed") => "slicing-closed",
            _ => return,
        };
        self.push(
            rule,
            path,
            format!(
                "Slicing {} → {}",
                from.unwrap_or("none"),
                to.unwrap_or("none")
            ),
            from.map(str::to_owned),
            to.map(str::to_owned),
        );
    }
}

/// A variant's own mustSupport means something only while its choice stays put: a choice whose
/// flag changed is reported itself, and one sliced by type speaks through its slices.
fn choice_settled(old: &Node, new: &Node, variant: &str) -> bool {
    let choice = |parent: &'_ Node| {
        parent
            .children
            .values()
            .find(|c| c.types.contains(variant))
            .map(|c| (c.must_support, c.slices.is_empty()))
    };
    matches!(
        (choice(old), choice(new)),
        (Some((before, true)), Some((after, true))) if before == after
    )
}

fn join(set: &BTreeSet<String>) -> String {
    set.iter().cloned().collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expression_reads_the_same_from_a_child_element() {
        let old = "value.ofType(Quantity).system.empty() or value.ofType(Quantity).system = 'u'";
        let new = "ofType(Quantity).system.empty() or ofType(Quantity).system = 'u'";
        assert!(same_after_move(
            "Observation",
            old,
            "Observation.value",
            new
        ));
        assert!(same_after_move(
            "Observation.value",
            new,
            "Observation",
            old
        ));
        // The same text on another element means something else.
        assert!(!same_after_move(
            "Observation",
            old,
            "Observation.value",
            old
        ));
    }

    #[test]
    fn only_paths_that_start_with_the_element_are_rewritten() {
        assert_eq!(
            relative_to("a.value.b or value.c", "value"),
            "a.value.b or c"
        );
        assert_eq!(relative_to("myvalue.x", "value"), "myvalue.x");
    }
}
