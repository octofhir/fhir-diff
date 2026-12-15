//! The effective element tree of a profile: its FHIR Schema merged over every schema it is
//! based on, down to the core type. Two versions of a profile are compared on these trees, so
//! a change inherited from a base profile counts as much as one the profile makes itself.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bigdecimal::BigDecimal;
use octofhir_fhirschema::types::{FhirSchemaConstraint, FhirSchemaSliceMatch, FhirSchemaSlicing};
use octofhir_fhirschema::{FhirSchema, FhirSchemaElement, FhirVersion, StructureDefinition};
use serde::Serialize;
use serde_json::Value;

use crate::package::{Definition, Loaded, Package};

/// Strength of a terminology binding, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    Example,
    Preferred,
    Extensible,
    Required,
}

impl Strength {
    fn parse(text: &str) -> Self {
        match text {
            "required" => Self::Required,
            "extensible" => Self::Extensible,
            "preferred" => Self::Preferred,
            _ => Self::Example,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Example => "example",
            Self::Preferred => "preferred",
            Self::Extensible => "extensible",
            Self::Required => "required",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Binding {
    pub strength: Strength,
    pub value_set: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Constraint {
    pub severity: String,
    pub expression: String,
    pub human: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slicing {
    pub rules: String,
    pub ordered: bool,
    pub discriminators: Vec<String>,
}

/// One element of the effective tree.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Node {
    pub min: u32,
    /// `None` is `*`.
    pub max: Option<u32>,
    /// The element's type, or for a choice element the types it may take.
    pub types: BTreeSet<String>,
    /// Profiles a Reference (or canonical) may point to.
    pub targets: BTreeSet<String>,
    pub must_support: bool,
    pub is_modifier: bool,
    pub binding: Option<Binding>,
    pub constraints: BTreeMap<String, Constraint>,
    /// `fixed[x]` / `pattern[x]` value.
    pub pattern: Option<Value>,
    pub slicing: Option<Slicing>,
    pub slices: BTreeMap<String, Node>,
    pub children: BTreeMap<String, Node>,
    /// Canonical of the extension an extension slice holds.
    pub extension_url: Option<String>,
}

impl Node {
    /// An element nothing constrains: what a missing slice or child is compared with.
    pub fn unconstrained() -> Self {
        Self {
            min: 0,
            max: None,
            types: BTreeSet::new(),
            targets: BTreeSet::new(),
            must_support: false,
            is_modifier: false,
            binding: None,
            constraints: BTreeMap::new(),
            pattern: None,
            slicing: None,
            slices: BTreeMap::new(),
            children: BTreeMap::new(),
            extension_url: None,
        }
    }
}

/// A profile (or extension definition) with its effective tree.
#[derive(Debug, Clone, Serialize)]
pub struct Profile {
    pub url: String,
    pub version: Option<String>,
    pub name: String,
    pub title: Option<String>,
    /// The resource or data type it constrains (`Patient`, `Extension`).
    pub type_name: String,
    pub base: Option<String>,
    pub kind: String,
    /// File in the package.
    pub file: String,
    #[serde(skip)]
    pub tree: Node,
}

// The current schema converter omits primitive limits. Keep their source
// element IDs (including named slices) alongside the converted schema.
type Bounds = BTreeMap<(String, String), Bound>;

#[derive(Clone, PartialEq)]
pub(crate) struct CodedUnit {
    system: String,
    code: String,
}

#[derive(Clone)]
pub(crate) enum Bound {
    Numeric(BigDecimal),
    Quantity(BigDecimal, CodedUnit),
    Date(String),
    Clock {
        source: String,
        minute: i64,
        seconds: String,
    },
    // Keep malformed limits distinct from a removed limit.
    Invalid,
}

impl Bound {
    pub(crate) fn text(&self) -> String {
        match self {
            Self::Numeric(n) => n.to_string(),
            Self::Quantity(n, unit) => format!("{n} {} ({})", unit.code, unit.system),
            Self::Date(s) | Self::Clock { source: s, .. } => s.clone(),
            Self::Invalid => unreachable!("invalid bounds are never compared"),
        }
    }

    pub(crate) fn compare(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Self::Numeric(a), Self::Numeric(b)) => Some(a.cmp(b)),
            (Self::Quantity(a, u), Self::Quantity(b, v)) if u == v => Some(a.cmp(b)),
            (Self::Date(a), Self::Date(b)) => {
                // A date can be just a year or month. Overlapping precision
                // gives no definite tightening or relaxation.
                if a.len() != b.len() && (a.starts_with(b) || b.starts_with(a)) {
                    return None;
                }
                Some(a.cmp(b))
            }
            (
                Self::Clock {
                    minute: a,
                    seconds: sa,
                    ..
                },
                Self::Clock {
                    minute: b,
                    seconds: sb,
                    ..
                },
            ) => Some((a, sa).cmp(&(b, sb))),
            // No implicit time zone or unit conversion.
            _ => None,
        }
    }
}

fn part(text: &str, width: usize) -> Option<u16> {
    if text.len() != width || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

// Return the validated date's day number, or no day for a year/month.
fn calendar_day(s: &str) -> Option<Option<i64>> {
    let mut parts = s.split('-');
    let year = part(parts.next()?, 4).filter(|&y| y > 0)?;
    let Some(month) = parts.next() else {
        return Some(None);
    };
    let month = usize::from(part(month, 2).filter(|m| (1..=12).contains(m))?) - 1;
    let Some(day) = parts.next() else {
        return Some(None);
    };
    let mut lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) {
        lengths[1] = 29;
    }
    let day = part(day, 2).filter(|d| (1..=lengths[month]).contains(d))?;
    if parts.next().is_some() {
        return None;
    }
    let y = i64::from(year) - 1;
    let prior_years = y * 365 + y / 4 - y / 100 + y / 400;
    Some(Some(
        prior_years + i64::from(lengths[..month].iter().sum::<u16>() + day),
    ))
}

fn date_bound(s: &str) -> Option<Bound> {
    calendar_day(s)?;
    Some(Bound::Date(s.to_owned()))
}

fn clock_bound(source: &str, clock: &str, start_minute: i64) -> Option<Bound> {
    let mut parts = clock.split(':');
    let hour = part(parts.next()?, 2).filter(|&h| h < 24)?;
    let minute = part(parts.next()?, 2).filter(|&m| m < 60)?;
    let seconds = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let (whole, fraction) = match seconds.split_once('.') {
        Some((whole, fraction))
            if !fraction.is_empty() && fraction.bytes().all(|b| b.is_ascii_digit()) =>
        {
            (whole, fraction.trim_end_matches('0'))
        }
        Some(_) => return None,
        None => (seconds, ""),
    };
    part(whole, 2).filter(|&s| s <= 60)?;
    // Two fixed digits plus fractional digits sort exactly, including leap seconds.
    Some(Bound::Clock {
        source: source.to_owned(),
        minute: start_minute + i64::from(hour * 60 + minute),
        seconds: format!("{whole}{fraction}"),
    })
}

fn timestamp_bound(s: &str) -> Option<Bound> {
    let (date, time) = s.split_once('T')?;
    let day = calendar_day(date)??;
    let (clock, offset) = if let Some(clock) = time.strip_suffix('Z') {
        (clock, 0)
    } else {
        let (clock, zone) = time.split_at(time.find(['+', '-'])?);
        let (hours, minutes) = zone[1..].split_once(':')?;
        let hours = part(hours, 2)?;
        let minutes = part(minutes, 2)?;
        if hours > 14 || minutes >= 60 || (hours == 14 && minutes != 0) {
            return None;
        }
        let sign = if zone.starts_with('-') { -1 } else { 1 };
        (clock, sign * i64::from(hours * 60 + minutes))
    };
    clock_bound(s, clock, day * 1440 - offset)
}

// Parse the original JSON token so close limits never round to the same f64.
fn decimal(value: &Value) -> Option<BigDecimal> {
    value.as_number()?.as_str().parse().ok()
}

fn quantity_bound(q: &Value) -> Option<Bound> {
    // A comparator describes a range. The unit label is display text only.
    if q.get("comparator").is_some() || q.get("_comparator").is_some() {
        return None;
    }
    let system = q["system"].as_str()?;
    let code = q["code"].as_str()?;
    if system.trim().is_empty() || code.trim().is_empty() {
        return None;
    }
    Some(Bound::Quantity(
        decimal(&q["value"])?,
        CodedUnit {
            system: system.to_owned(),
            code: code.to_owned(),
        },
    ))
}

fn bounds_of(json: &Value) -> Bounds {
    let mut bounds = Bounds::new();
    let elements = json["differential"]["element"]
        .as_array()
        .or_else(|| json["snapshot"]["element"].as_array());
    for element in elements.into_iter().flatten() {
        let Some(path) = element["id"].as_str().or_else(|| element["path"].as_str()) else {
            continue;
        };
        for (key, value) in element.as_object().into_iter().flatten() {
            let limit = match key.as_str() {
                "minValueDate" | "maxValueDate" => value.as_str().and_then(date_bound),
                "minValueTime" | "maxValueTime" => {
                    value.as_str().and_then(|s| clock_bound(s, s, 0))
                }
                "minValueInstant" | "maxValueInstant" => value.as_str().and_then(timestamp_bound),
                "minValueDateTime" | "maxValueDateTime" => value.as_str().and_then(|s| {
                    if s.contains('T') {
                        timestamp_bound(s)
                    } else {
                        date_bound(s)
                    }
                }),
                "maxLength"
                | "minValueInteger"
                | "maxValueInteger"
                | "minValuePositiveInt"
                | "maxValuePositiveInt"
                | "minValueUnsignedInt"
                | "maxValueUnsignedInt" => value.as_i64().map(BigDecimal::from).map(Bound::Numeric),
                "minValueInteger64" | "maxValueInteger64" => value
                    .as_str()
                    .and_then(|n| n.parse::<i64>().ok())
                    .map(BigDecimal::from)
                    .map(Bound::Numeric),
                "minValueDecimal" | "maxValueDecimal" => decimal(value).map(Bound::Numeric),
                "minValueQuantity" | "maxValueQuantity" => quantity_bound(value),
                _ => continue,
            };
            bounds.insert(
                (path.to_owned(), key.clone()),
                limit.unwrap_or(Bound::Invalid),
            );
        }
    }
    bounds
}

/// Extra declaration details that the public tree does not represent.
#[derive(Clone, Default)]
pub(crate) struct Declarations {
    pub exact: BTreeMap<String, bool>,
    pub extensions: BTreeMap<String, BTreeSet<String>>,
    pub order: BTreeMap<String, Vec<String>>,
}

impl Declarations {
    fn read(json: &Value) -> Self {
        let mut result = Self::default();
        let elements = json["differential"]["element"]
            .as_array()
            .or_else(|| json["snapshot"]["element"].as_array());
        for element in elements.into_iter().flatten() {
            let Some(id) = element["id"].as_str().or_else(|| element["path"].as_str()) else {
                continue;
            };
            let mut path = id.replace("[x]", "");
            if let Some(name) = element["sliceName"].as_str()
                && !path.ends_with(&format!(":{name}"))
            {
                path.push(':');
                path.push_str(name);
            }
            // Conversion stores only the first Extension profile. The full set
            // is a disjunction, so profile order has no significance.
            let profiles: BTreeSet<_> = element["type"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|ty| ty["code"] == "Extension")
                .filter_map(|ty| ty["profile"].as_array())
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            if !profiles.is_empty() {
                result.extensions.insert(path.clone(), profiles);
            }
            if let Some(name) = element["sliceName"].as_str() {
                let parent = path.rsplit_once(':').map_or(path.as_str(), |(p, _)| p);
                result
                    .order
                    .entry(parent.to_owned())
                    .or_default()
                    .push(name.to_owned());
            }
            for (key, value) in element.as_object().into_iter().flatten() {
                if (value.is_object() || value.is_array())
                    && (key.starts_with("fixed") || key.starts_with("pattern"))
                {
                    result.exact.insert(path.clone(), key.starts_with("fixed"));
                }
            }
        }
        result
    }
}

#[derive(Clone)]
struct Entry {
    schema: FhirSchema,
    package: String,
    package_version: String,
    bounds: Bounds,
    declarations: Declarations,
}

fn identity(schema: &FhirSchema) -> String {
    match &schema.version {
        Some(version) => format!("{}|{version}", schema.url),
        None => schema.url.clone(),
    }
}

/// Every schema a package's profiles may be based on: the package's own, its dependencies'
/// and the core release's.
pub struct Pool {
    entries: HashMap<String, Entry>,
    versions: HashMap<String, BTreeSet<String>>,
    ambiguous: BTreeSet<String>,
    package_pins: BTreeMap<String, String>,
    pub(crate) duplicate_profiles: BTreeSet<String>,
    core_version: String,
    core: &'static HashMap<String, FhirSchema>,
    /// The package's own constraint definitions, in file order.
    own: Vec<(String, FhirSchema, Definition)>,
    /// Definitions that did not convert, with the reason.
    pub skipped: Vec<(String, String)>,
    /// Bases that were not found (compared over the core type instead).
    pub missing: std::cell::RefCell<BTreeSet<String>>,
    /// Bases found only among the other package's dependencies (see [`Pool::borrow_bases`]).
    pub borrowed: BTreeSet<String>,
}

const CORE_PREFIX: &str = "http://hl7.org/fhir/StructureDefinition/";

/// The core release of a package's `fhirVersions`.
pub fn release(fhir_versions: &[String]) -> FhirVersion {
    let version = fhir_versions.first().map(String::as_str).unwrap_or("4.0.1");
    if version.starts_with("4.3") {
        FhirVersion::R4B
    } else if version.starts_with("5.") {
        FhirVersion::R5
    } else if version.starts_with("6.") {
        FhirVersion::R6
    } else {
        FhirVersion::R4
    }
}

impl Pool {
    pub fn new(loaded: &Loaded) -> Self {
        let core = octofhir_fhirschema::get_schemas(release(&loaded.package.fhir_versions));
        let mut pool = Self {
            entries: HashMap::new(),
            versions: HashMap::new(),
            ambiguous: BTreeSet::new(),
            package_pins: loaded.package.dependencies.clone(),
            duplicate_profiles: BTreeSet::new(),
            core_version: loaded
                .package
                .fhir_versions
                .first()
                .cloned()
                .unwrap_or_else(|| "4.0.1".into()),
            core,
            own: Vec::new(),
            skipped: Vec::new(),
            missing: Default::default(),
            borrowed: BTreeSet::new(),
        };
        for package in &loaded.dependencies {
            if pool.conflicts(&package.name, &package.version) {
                pool.skipped.push((
                    package.id(),
                    format!(
                        "dependency version does not match the manifest pin {}",
                        pool.package_pins[&package.name]
                    ),
                ));
                continue;
            }
            pool.register(package, false);
        }
        pool.register(&loaded.package, true);
        pool.own
            .retain(|(url, _, _)| !pool.duplicate_profiles.contains(url));
        for url in &pool.duplicate_profiles {
            pool.skipped.push((
                url.clone(),
                "ambiguous profile canonical in root package".into(),
            ));
        }
        pool.skipped.sort();
        pool
    }

    fn conflicts(&self, name: &str, version: &str) -> bool {
        self.package_pins.get(name).is_some_and(|pin| {
            let release = pin.split(['-', '+']).next().unwrap_or_default();
            release.split('.').count() == 3
                && release.split('.').all(|p| p.parse::<u32>().is_ok())
                && pin != version
        })
    }

    fn register(&mut self, package: &Package, own: bool) {
        let mut urls = BTreeSet::new();
        for definition in &package.definitions {
            let schema = match convert(&definition.json) {
                Ok(schema) => schema,
                Err(error) => {
                    self.skipped.push((definition.file.clone(), error));
                    continue;
                }
            };
            if own && definition.json["derivation"] == "constraint" {
                if !urls.insert(schema.url.clone()) {
                    self.duplicate_profiles.insert(schema.url.clone());
                }
                self.own
                    .push((schema.url.clone(), schema.clone(), definition.clone()));
            }
            let key = identity(&schema);
            self.versions
                .entry(schema.url.clone())
                .or_default()
                .insert(key.clone());
            if self.entries.contains_key(&key) {
                self.ambiguous.insert(key);
                continue;
            }
            self.entries.insert(
                key,
                Entry {
                    schema,
                    package: package.name.clone(),
                    package_version: package.version.clone(),
                    bounds: bounds_of(&definition.json),
                    declarations: Declarations::read(&definition.json),
                },
            );
        }
    }

    /// Resolve the resource version independently of the package version.
    fn entry(&self, canonical: &str) -> Option<&Entry> {
        let key = if canonical.contains('|') {
            canonical
        } else {
            let keys = self.versions.get(canonical)?;
            if keys.len() != 1 {
                return None;
            }
            keys.first()?
        };
        if self.ambiguous.contains(key) {
            return None;
        }
        self.entries.get(key)
    }

    /// The pools of two packages compared with each other, each lent the bases it lacks by the
    /// other ([`Pool::borrow_bases`]).
    pub fn pair(old: &Loaded, new: &Loaded) -> (Self, Self) {
        let (mut old_pool, mut new_pool) = (Self::new(old), Self::new(new));
        old_pool.borrow_bases(&new_pool);
        new_pool.borrow_bases(&old_pool);
        (old_pool, new_pool)
    }

    /// Borrow a unique compatible base only when this pool has no local candidates.
    pub fn borrow_bases(&mut self, other: &Pool) {
        let mut pending: Vec<_> = self
            .own
            .iter()
            .filter_map(|(_, schema, _)| schema.base.clone())
            .collect();
        let mut seen = BTreeSet::new();
        while let Some(base) = pending.pop() {
            if !seen.insert(base.clone()) {
                continue;
            }
            if let Some(schema) = self.schema(&base) {
                pending.extend(schema.base.clone());
                continue;
            }
            let url = base.split('|').next().unwrap_or(&base);
            let already_borrowed = self
                .borrowed
                .iter()
                .any(|b| b.split('|').next() == Some(url));
            if (self.versions.contains_key(url) && !already_borrowed)
                || self.core_version != other.core_version
            {
                continue;
            }
            let Some(entry) = other.entry(&base) else {
                continue;
            };
            if self.conflicts(&entry.package, &entry.package_version) {
                continue;
            }
            let key = identity(&entry.schema);
            pending.extend(entry.schema.base.clone());
            // Import the candidate identities as well: borrowing a single pinned
            // entry must not make an ambiguous unpinned URL look unique.
            self.versions
                .insert(url.to_owned(), other.versions[url].clone());
            self.entries.insert(key, entry.clone());
            self.borrowed.insert(base);
        }
    }

    fn ancestry(&self, url: &str) -> Vec<&Entry> {
        let mut current = self.entry(url);
        let mut seen = BTreeSet::new();
        let mut chain = Vec::new();
        while let Some(entry) = current {
            if !seen.insert(identity(&entry.schema)) {
                break;
            }
            chain.push(entry);
            current = entry
                .schema
                .base
                .as_deref()
                .and_then(|base| self.entry(base));
        }
        chain
    }

    pub(crate) fn effective_bounds(&self, url: &str) -> BTreeMap<(&str, &str), &Bound> {
        let mut result = BTreeMap::new();
        for entry in self.ancestry(url) {
            for ((path, key), value) in &entry.bounds {
                result.entry((path.as_str(), key.as_str())).or_insert(value);
            }
        }
        result
    }

    pub(crate) fn declarations(&self, url: &str) -> Declarations {
        let mut result = Declarations::default();
        for entry in self.ancestry(url).into_iter().rev() {
            result.exact.extend(entry.declarations.exact.clone());
            result
                .extensions
                .extend(entry.declarations.extensions.clone());
            for (path, names) in &entry.declarations.order {
                let order = result.order.entry(path.clone()).or_default();
                if order.iter().all(|name| names.contains(name)) {
                    order.clone_from(names);
                } else {
                    for name in names {
                        if !order.contains(name) {
                            order.push(name.clone());
                        }
                    }
                }
            }
        }
        result
    }

    fn schema(&self, url: &str) -> Option<&FhirSchema> {
        let (plain, version) = url
            .split_once('|')
            .map_or((url, None), |(u, v)| (u, Some(v)));
        if self.versions.contains_key(plain) {
            return self.entry(url).map(|entry| &entry.schema);
        }
        let core = self.core.get(plain.strip_prefix(CORE_PREFIX)?)?;
        version
            .is_none_or(|pin| pin == core.version.as_deref().unwrap_or(&self.core_version))
            .then_some(core)
    }

    pub(crate) fn unavailable(&self, url: &str) -> String {
        let plain = url.split('|').next().unwrap_or(url);
        let reason = match self.versions.get(plain) {
            Some(versions) if self.ambiguous.contains(url) || !url.contains('|') => format!(
                "is ambiguous ({})",
                versions.iter().cloned().collect::<Vec<_>>().join(", ")
            ),
            Some(_) => "does not match any loaded version".to_owned(),
            None if url.contains('|') => "has no matching version".to_owned(),
            None => "is in no loaded package".to_owned(),
        };
        format!("base {url} {reason}; compared over the core type")
    }

    /// The package's profiles and extension definitions with their effective trees.
    pub fn profiles(&self) -> Vec<Profile> {
        self.own
            .iter()
            .map(|(url, schema, definition)| Profile {
                url: url.clone(),
                version: schema.version.clone(),
                name: schema.name.clone(),
                title: definition.json["title"].as_str().map(str::to_owned),
                type_name: schema.type_name.clone(),
                base: schema.base.clone(),
                kind: schema.kind.clone(),
                file: definition.file.clone(),
                tree: self.effective(schema),
            })
            .collect()
    }

    /// The type a profile constrains (`Patient` for US Core Patient), or the type itself for a
    /// core URL.
    pub fn type_of(&self, url: &str) -> Option<String> {
        self.schema(url).map(|schema| schema.type_name.clone())
    }

    /// The core definition of element `child` of type `type_name`: what a child that only one
    /// version constrains is compared with.
    pub fn base_node(&self, type_name: &str, child: &str) -> Option<Node> {
        let schema = self.core.get(type_name)?;
        let parent = level(schema);
        let element = parent.elements.as_ref()?.get(child)?;
        Some(node(self.core, element, Some(&parent), child))
    }

    /// `schema` merged over its base chain, as one tree rooted at the constrained type.
    pub fn effective(&self, schema: &FhirSchema) -> Node {
        let mut chain = vec![level(schema)];
        let mut seen = BTreeSet::from([identity(schema)]);
        let mut current = schema.base.clone();
        while let Some(base) = current {
            let Some(base_schema) = self.schema(&base) else {
                // A base from a package the manifest does not list: carry on from the core
                // type, so the comparison still sees the core definitions.
                self.missing.borrow_mut().insert(base.clone());
                if let Some(core) = self.core.get(&schema.type_name)
                    && seen.insert(identity(core))
                    && !base.starts_with(CORE_PREFIX)
                {
                    chain.push(level(core));
                }
                break;
            };
            if !seen.insert(identity(base_schema)) {
                break;
            }
            chain.push(level(base_schema));
            current = base_schema.base.clone();
        }
        let merged = chain
            .into_iter()
            .rev()
            .reduce(|base, overlay| merge(&base, &overlay))
            .unwrap_or_default();
        let mut root = node(self.core, &merged, None, "");
        root.min = 0;
        root.max = None;
        root.types = BTreeSet::from([schema.type_name.clone()]);
        root
    }
}

fn convert(json: &Value) -> Result<FhirSchema, String> {
    let mut input = json.clone();
    // The converter reads the root from the snapshot first. The snapshot may
    // repeat constraints from an older release of a dependency. Rebuild those
    // from the selected base and give explicit differential changes precedence.
    if json["derivation"] == "constraint"
        && let Some(snapshot) = input
            .get_mut("snapshot")
            .and_then(|s| s.get_mut("element"))
            .and_then(Value::as_array_mut)
        && let Some(root) = snapshot.iter_mut().find(|e| e["path"] == json["type"])
    {
        let mut rules = root
            .get_mut("constraint")
            .and_then(Value::as_array_mut)
            .map(std::mem::take)
            .unwrap_or_default();
        rules.retain(|c| {
            c["source"]
                .as_str()
                .is_none_or(|source| source.split('|').next() == json["url"].as_str())
        });
        if let Some(declared) = json["differential"]["element"]
            .as_array()
            .and_then(|elements| elements.iter().find(|e| e["path"] == json["type"]))
            .and_then(|e| e["constraint"].as_array())
        {
            rules.extend_from_slice(declared);
        }
        root["constraint"] = Value::Array(rules);
    }
    let definition: StructureDefinition =
        serde_json::from_value(input).map_err(|e| e.to_string())?;
    octofhir_fhirschema::translate(definition, None).map_err(|e| e.to_string())
}

/// A schema's top level as an element, so every level merges the same way.
fn level(schema: &FhirSchema) -> FhirSchemaElement {
    let mut constraint = schema.constraint.clone();
    // Mirror the FHIRSchema compiler's correction of the R5 Base snapshot.
    // ele-1 originates on Element, a sibling of Resource under Base.
    if schema.url == "http://hl7.org/fhir/StructureDefinition/Base"
        && let Some(rules) = &mut constraint
        && rules
            .get("ele-1")
            .is_some_and(|c| c.expression == "hasValue() or (children().count() > id.count())")
    {
        rules.remove("ele-1");
    }
    FhirSchemaElement {
        type_name: Some(schema.type_name.clone()),
        elements: schema.elements.clone(),
        required: schema.required.clone(),
        excluded: schema.excluded.clone(),
        constraint,
        extensions: schema.extensions.clone(),
        ..Default::default()
    }
}

/// `overlay` over `base`: the overlay's constraints win, collections are united.
fn merge(base: &FhirSchemaElement, overlay: &FhirSchemaElement) -> FhirSchemaElement {
    let mut result = base.clone();
    macro_rules! take {
        ($($field:ident),*) => {$(
            if overlay.$field.is_some() {
                result.$field = overlay.$field.clone();
            }
        )*};
    }
    take!(
        type_name,
        array,
        min,
        max,
        refers,
        binding,
        pattern,
        choices,
        choice_of,
        url,
        must_support,
        is_modifier,
        short
    );
    if overlay.pattern.is_some() {
        result.pattern_exact = overlay.pattern_exact;
    }
    if let Some(extensions) = overlay.extensions.as_ref().and_then(Value::as_object) {
        let mut combined = result
            .extensions
            .take()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        for (name, extension) in extensions {
            if let Some(previous) = combined.get_mut(name).and_then(Value::as_object_mut)
                && let Some(fields) = extension.as_object()
            {
                previous.extend(fields.clone());
            } else {
                combined.insert(name.clone(), extension.clone());
            }
        }
        result.extensions = Some(Value::Object(combined));
    }
    if let Some(constraints) = &overlay.constraint {
        let merged = result.constraint.get_or_insert_with(HashMap::new);
        for (key, constraint) in constraints {
            merged.insert(key.clone(), constraint.clone());
        }
    }
    for (target, source) in [
        (&mut result.required, &overlay.required),
        (&mut result.excluded, &overlay.excluded),
    ] {
        if let Some(names) = source {
            let list = target.get_or_insert_with(Vec::new);
            for name in names {
                if !list.contains(name) {
                    list.push(name.clone());
                }
            }
        }
    }
    if let Some(elements) = &overlay.elements {
        let merged = result.elements.get_or_insert_with(HashMap::new);
        for (name, element) in elements {
            let next = match merged.get(name) {
                Some(existing) => merge(existing, element),
                None => element.clone(),
            };
            merged.insert(name.clone(), next);
        }
    }
    if let Some(slicing) = &overlay.slicing {
        result.slicing = Some(merge_slicing(result.slicing.as_ref(), slicing));
    }
    result
}

fn merge_slicing(
    base: Option<&FhirSchemaSlicing>,
    overlay: &FhirSchemaSlicing,
) -> FhirSchemaSlicing {
    let Some(base) = base else {
        return overlay.clone();
    };
    let mut result = base.clone();
    if overlay.discriminator.is_some() {
        result.discriminator = overlay.discriminator.clone();
    }
    if overlay.rules.is_some() {
        result.rules = overlay.rules.clone();
    }
    if overlay.ordered.is_some() {
        result.ordered = overlay.ordered;
    }
    if let Some(slices) = &overlay.slices {
        let merged = result.slices.get_or_insert_with(HashMap::new);
        for (name, slice) in slices {
            let next = match merged.get(name) {
                Some(existing) => FhirSchemaSliceMatch {
                    match_value: slice.match_value.clone().or(existing.match_value.clone()),
                    schema: match (&existing.schema, &slice.schema) {
                        (Some(a), Some(b)) => Some(merge(a, b)),
                        (a, b) => b.clone().or(a.clone()),
                    },
                    min: slice.min.or(existing.min),
                    max: slice.max.or(existing.max),
                },
                None => slice.clone(),
            };
            merged.insert(name.clone(), next);
        }
    }
    result
}

/// The node of `element` (named `name` in a parent whose `required` / `excluded` lists
/// apply to it).
fn node(
    core: &HashMap<String, FhirSchema>,
    element: &FhirSchemaElement,
    parent: Option<&FhirSchemaElement>,
    name: &str,
) -> Node {
    let listed =
        |list: Option<&Vec<String>>| list.is_some_and(|names| names.iter().any(|n| n == name));
    let required = parent.is_some_and(|p| listed(p.required.as_ref()));
    let excluded = parent.is_some_and(|p| listed(p.excluded.as_ref()));
    let min = element.min.unwrap_or(0).max(0) as u32;
    let min = if required { min.max(1) } else { min };
    let max = if excluded {
        Some(0)
    } else if element.array == Some(true) {
        element.max.map(|max| max.max(0) as u32)
    } else {
        Some(element.max.map_or(1, |max| max.max(0) as u32))
    };
    let types = match &element.choices {
        Some(choices) => choices.iter().cloned().collect(),
        None => element.type_name.iter().cloned().collect(),
    };
    // What the element's type itself requires or forbids of its children (Narrative.status).
    let type_schema = element.type_name.as_deref().and_then(|t| core.get(t));
    let mut scope = element.clone();
    if let Some(type_schema) = type_schema {
        for (target, source) in [
            (&mut scope.required, &type_schema.required),
            (&mut scope.excluded, &type_schema.excluded),
        ] {
            for name in source.iter().flatten() {
                let list = target.get_or_insert_with(Vec::new);
                if !list.contains(name) {
                    list.push(name.clone());
                }
            }
        }
    }
    let mut children: BTreeMap<String, Node> = element
        .elements
        .iter()
        .flatten()
        .map(|(child, schema)| {
            // A nested constraint (`type.coding` min 1) says nothing of what the child
            // inherits from its type (`CodeableConcept.coding` repeats): merge it over that.
            let inherited = element
                .type_name
                .as_deref()
                .and_then(|type_name| core.get(type_name))
                .and_then(|type_schema| type_schema.elements.as_ref()?.get(child));
            let schema = match inherited {
                Some(base) => merge(base, schema),
                None => schema.clone(),
            };
            (child.clone(), node(core, &schema, Some(&scope), child))
        })
        .collect();
    normalize_choices(&mut children);
    let (slicing, slices) = match &element.slicing {
        Some(slicing) => (
            Some(Slicing {
                rules: slicing.rules.clone().unwrap_or_else(|| "open".to_owned()),
                ordered: slicing.ordered.unwrap_or(false),
                discriminators: slicing
                    .discriminator
                    .iter()
                    .flatten()
                    .map(|d| format!("{}:{}", d.type_name, d.path))
                    .collect(),
            }),
            slicing
                .slices
                .iter()
                .flatten()
                .map(|(slice_name, slice)| {
                    // An extension slice's cardinality is in the parent's `extensions`.
                    let extension = matches!(name, "extension" | "modifierExtension")
                        .then(|| parent.and_then(|p| p.extensions.as_ref()?.get(slice_name)))
                        .flatten();
                    (
                        slice_name.clone(),
                        slice_node(core, element, slice, extension),
                    )
                })
                .collect(),
        ),
        None => (None, BTreeMap::new()),
    };
    Node {
        min,
        max,
        types,
        targets: element.refers.iter().flatten().cloned().collect(),
        must_support: element.must_support.unwrap_or(false),
        is_modifier: element.is_modifier.unwrap_or(false),
        binding: element.binding.as_ref().map(|binding| Binding {
            strength: Strength::parse(&binding.strength),
            value_set: binding.value_set.clone(),
        }),
        constraints: element
            .constraint
            .iter()
            .flatten()
            .map(|(key, constraint)| (key.clone(), constraint_of(constraint)))
            .collect(),
        pattern: element
            .pattern
            .as_ref()
            .map(|pattern| pattern.value.clone()),
        slicing,
        slices,
        children,
        extension_url: element.url.clone(),
    }
}

/// A profile may narrow a choice through one of its variants (`Observation.effectiveDateTime`
/// with `min` 1 restricts `effective[x]` to dateTime and requires it) rather than through the
/// choice element's own types: carry that onto the choice element, so both ways of saying it
/// compare equal.
fn normalize_choices(children: &mut BTreeMap<String, Node>) {
    let choices: Vec<(String, Vec<String>)> = children
        .iter()
        .filter(|(_, node)| {
            node.types.len() > 1 || node.types.iter().any(|t| looks_like_variant(t))
        })
        .map(|(name, node)| (name.clone(), node.types.iter().cloned().collect()))
        .collect();
    for (name, variants) in choices {
        let present: Vec<String> = variants
            .iter()
            .filter(|variant| children.contains_key(*variant))
            .cloned()
            .collect();
        if present.is_empty() {
            continue;
        }
        let required: Vec<&String> = present
            .iter()
            .filter(|variant| children[*variant].min >= 1)
            .collect();
        let excluded: BTreeSet<String> = present
            .iter()
            .filter(|variant| children[*variant].max == Some(0))
            .cloned()
            .collect();
        let only = (required.len() == 1).then(|| required[0].clone());
        // A variant named by a type slice keeps its own mustSupport; one named by the
        // renamed path (`effectiveDateTime`) is the choice element itself.
        let sliced = !children[&name].slices.is_empty();
        let variant_must_support = !sliced
            && only
                .as_ref()
                .is_some_and(|variant| children[variant].must_support);
        if let Some(choice) = children.get_mut(&name) {
            if let Some(only) = only {
                choice.min = choice.min.max(1);
                choice.types = BTreeSet::from([only]);
                choice.must_support |= variant_must_support;
            }
            choice.types.retain(|variant| !excluded.contains(variant));
        }
    }
}

/// Whether a type name is a choice variant (`valueQuantity`): a lowercase prefix then an
/// uppercase type name.
fn looks_like_variant(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(char::is_lowercase) && name.chars().any(char::is_uppercase)
}

/// Whether `name` is one of the variants a sibling choice element lists.
pub fn is_variant(siblings: &BTreeMap<String, Node>, name: &str) -> bool {
    siblings
        .values()
        .any(|node| node.types.contains(name) && node.types.iter().all(|t| looks_like_variant(t)))
}

/// A slice: its schema over the sliced element (a slice of `Coverage.class` keeps what
/// `class` requires of its children), with the slice's own cardinality.
fn slice_node(
    core: &HashMap<String, FhirSchema>,
    sliced: &FhirSchemaElement,
    slice: &FhirSchemaSliceMatch,
    extension: Option<&Value>,
) -> Node {
    let mut base = sliced.clone();
    base.slicing = None;
    base.min = None;
    base.max = None;
    let schema = match &slice.schema {
        Some(schema) => merge(&base, schema),
        None => base,
    };
    let mut slice_node = node(core, &schema, None, "");
    if slice_node.extension_url.is_none() {
        slice_node.extension_url = extension.and_then(|e| e["url"].as_str()).map(str::to_owned);
    }
    let number = |value: Option<&Value>| match value {
        Some(Value::Number(n)) => n.as_u64().map(|n| n as u32),
        Some(Value::String(s)) => s.parse().ok(),
        _ => None,
    };
    let unbounded = |value: Option<&Value>| matches!(value, Some(Value::String(s)) if s == "*");
    slice_node.min = slice
        .min
        .map(|min| min.max(0) as u32)
        .or_else(|| number(extension.and_then(|e| e.get("min"))))
        .unwrap_or(0);
    slice_node.max = match slice.max {
        Some(max) => Some(max.max(0) as u32),
        None => match extension.and_then(|e| e.get("max")) {
            max if unbounded(max) => None,
            Some(max) => number(Some(max)),
            None => slice
                .schema
                .as_ref()
                .and_then(|s| s.max)
                .map(|max| max.max(0) as u32),
        },
    };
    slice_node
}

fn constraint_of(constraint: &FhirSchemaConstraint) -> Constraint {
    Constraint {
        severity: constraint.severity.clone(),
        expression: constraint.expression.clone(),
        human: constraint.human.clone(),
    }
}
