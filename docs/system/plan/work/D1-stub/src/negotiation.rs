use crate::{
    Error, Result,
    author::{Params, RasterEffect, RasterKernel, TextChecker},
};
use std::any::TypeId;
use std::collections::BTreeMap;

pub type Digest = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u16, pub u16);
impl Version {
    fn serves(self, v: Self) -> bool {
        self.0 == v.0 && self.1 >= v.1
    }
}
pub const V1: Version = Version(1, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Anim,
    Outputs,
    Feedback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    Graph,
    Kernel,
    Check,
    Data,
    Session,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Wasm,
    Native,
    Data,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sink {
    Preview,
    Writer,
    Review,
    Library,
    Panel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    author: Option<TypeId>,
    pub requires_entry: Option<&'static str>,
    pub id: &'static str,
    pub kind: &'static str,
    pub version: Version,
    pub path: Path,
    pub variants: Vec<Variant>,
    pub required: Vec<(Feature, Version)>,
    pub optional: Vec<(Feature, Version)>,
    pub depth_required: bool,
    pub registry_minor: u16,
}

impl Entry {
    pub fn effect<E: RasterEffect + 'static>(id: &'static str) -> Self {
        Self::raster::<E::Params>(id, Path::Graph).typed::<E>()
    }
    pub fn kernel<K: RasterKernel + 'static>(id: &'static str) -> Self {
        Self::raster::<K::Params>(id, Path::Kernel).typed::<K>()
    }
    fn raster<P: Params>(id: &'static str, path: Path) -> Self {
        let mut row = Self::new(id, "raster.effect", path);
        if !P::LANES.is_empty() {
            row.required.push((Feature::Anim, V1))
        }
        row
    }
    pub fn checker<C: TextChecker + 'static>(id: &'static str) -> Self {
        Self::new(id, "text.checker", Path::Check).typed::<C>()
    }
    fn typed<T: 'static>(mut self) -> Self {
        self.author = Some(TypeId::of::<T>());
        self
    }
    pub fn preset(id: &'static str) -> Self {
        Self::new(id, "asset.preset", Path::Data)
    }
    pub fn new(id: &'static str, kind: &'static str, path: Path) -> Self {
        Self {
            author: None,
            requires_entry: None,
            id,
            kind,
            version: V1,
            path,
            variants: vec![if path == Path::Data {
                Variant::Data
            } else {
                Variant::Wasm
            }],
            required: vec![],
            optional: vec![],
            depth_required: false,
            registry_minor: 0,
        }
    }
    fn valid(&self) -> bool {
        let features: Vec<_> = self
            .required
            .iter()
            .chain(&self.optional)
            .map(|(x, _)| *x)
            .collect();
        self.version.0 == 1
            && self.version.1 <= 1
            && self
                .required
                .iter()
                .chain(&self.optional)
                .all(|(_, v)| *v == V1)
            && (features.is_empty() || matches!(self.path, Path::Graph | Path::Kernel))
            && !self
                .variants
                .iter()
                .enumerate()
                .any(|(i, v)| self.variants[..i].contains(v))
            && !self.variants.is_empty()
            && self
                .variants
                .iter()
                .all(|v| (*v == Variant::Data) == (self.path == Path::Data))
            && !features
                .iter()
                .enumerate()
                .any(|(i, f)| features[..i].contains(f))
            && (!self.depth_required || features.contains(&Feature::Outputs))
    }
}

pub struct Package {
    pub id: &'static str,
    pub digest: Digest,
    pub abi: (u16, u16),
    pub wire_min: Version,
    pub entries: Vec<Entry>,
}

#[derive(Clone)]
pub struct Route {
    pub slot: &'static str,
    pub kind: &'static str,
    pub version: Version,
    pub path: Path,
    pub variant: Variant,
    pub profile: &'static str,
    pub features: Vec<(Feature, Version)>,
    pub depth: bool,
    pub sinks: Vec<Sink>,
}

pub struct Offer {
    pub registry: Version,
    pub known: Vec<(&'static str, Path, u16)>,
    pub routes: Vec<Route>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub package: &'static str,
    pub digest: Digest,
    pub entry: &'static str,
    pub kind: &'static str,
    pub version: Version,
    pub path: Path,
    pub variant: Variant,
    pub profile: &'static str,
    pub depth: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub(crate) author: Option<TypeId>,
    pub(crate) pin: Pin,
    pub(crate) slot: &'static str,
    pub(crate) missing: Vec<Feature>,
    pub(crate) depth_available: bool,
}
impl Candidate {
    pub fn pin(&self) -> &Pin {
        &self.pin
    }
    pub fn slot(&self) -> &str {
        self.slot
    }
    pub fn missing(&self) -> &[Feature] {
        &self.missing
    }
    pub fn require_depth(mut self) -> Result<Self> {
        if !self.depth_available {
            return Err(Error::MissingOutput);
        }
        self.pin.depth = true;
        Ok(self)
    }
    pub fn validate_output(&self, depth_written: bool) -> Result<()> {
        if self.pin.depth != depth_written {
            return Err(Error::BadOutput);
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Binding {
    pub id: &'static str,
    pub index: usize,
    pub choices: Vec<Candidate>,
    pub refused: Vec<(&'static str, Error)>,
}
impl Binding {
    pub fn reopen(&self, pin: &Pin, slot: &str) -> Result<Candidate> {
        for choice in &self.choices {
            if choice.slot != slot {
                continue;
            }
            let mut candidate = choice.clone();
            if pin.depth && candidate.depth_available {
                candidate.pin.depth = true
            }
            if &candidate.pin == pin {
                return Ok(candidate);
            }
        }
        Err(Error::MissingPin)
    }
}

fn candidate(package: &Package, e: &Entry, r: &Route) -> Result<Candidate> {
    if !r.version.serves(e.version) {
        return Err(Error::Version);
    }
    if e.path != r.path || !e.variants.contains(&r.variant) {
        return Err(Error::MissingRoute);
    }
    let offered = |(feature, version): &(Feature, Version)| {
        r.features
            .iter()
            .any(|(f, v)| feature == f && v.serves(*version))
    };
    for req in &e.required {
        if !offered(req) {
            return Err(Error::Extension(req.0));
        }
    }
    let missing = e
        .optional
        .iter()
        .filter(|req| !offered(req))
        .map(|r| r.0)
        .collect();
    let depth_available = r.depth
        && e.required
            .iter()
            .chain(&e.optional)
            .any(|req| req.0 == Feature::Outputs && offered(req));
    if e.depth_required && !depth_available {
        return Err(Error::MissingOutput);
    }
    let sinks: &[Sink] = match e.path {
        Path::Graph | Path::Kernel => &[Sink::Preview, Sink::Writer],
        Path::Check => &[Sink::Review],
        Path::Data => &[Sink::Library],
        Path::Session => &[Sink::Panel],
    };
    if !sinks.iter().all(|s| r.sinks.contains(s)) {
        return Err(Error::MissingRoute);
    }
    let pin = Pin {
        package: package.id,
        digest: package.digest,
        entry: e.id,
        kind: e.kind,
        version: e.version,
        path: e.path,
        variant: r.variant,
        profile: r.profile,
        depth: e.depth_required,
    };
    Ok(Candidate {
        author: e.author,
        pin,
        slot: r.slot,
        missing,
        depth_available,
    })
}

pub fn negotiate(package: &Package, host: &Offer) -> Result<Vec<Binding>> {
    if package.abi != (4, 1) {
        return Err(Error::Abi);
    }
    if package.wire_min.0 != 4 || host.registry.0 != 4 {
        return Err(Error::Registry);
    }
    if package.entries.iter().map(|e| e.registry_minor).max() != Some(package.wire_min.1) {
        return Err(Error::BadManifest);
    }
    let mut result = Vec::new();
    let mut ids = BTreeMap::new();
    for (index, e) in package.entries.iter().enumerate() {
        if e.id.is_empty() || ids.insert(e.id, index).is_some() || e.version.0 == 0 {
            return Err(Error::BadManifest);
        }
        let mut row = Binding {
            id: e.id,
            index,
            choices: vec![],
            refused: vec![],
        };
        if e.registry_minor > host.registry.1 {
            row.refused.push(("", Error::Registry));
        } else {
            if !host
                .known
                .iter()
                .any(|&(k, p, floor)| k == e.kind && e.path == p && floor <= e.registry_minor)
                || !e.valid()
            {
                return Err(Error::BadManifest);
            }
            for route in host.routes.iter().filter(|r| r.kind == e.kind) {
                match candidate(package, e, route) {
                    Ok(c) => row.choices.push(c),
                    Err(reason) => row.refused.push((route.slot, reason)),
                }
            }
            if row.choices.is_empty() && row.refused.is_empty() {
                row.refused.push(("", Error::NoSlot))
            }
        }
        result.push(row);
    }
    let mut dependents = vec![Vec::new(); result.len()];
    let mut ready = Vec::new();
    for (i, entry) in package.entries.iter().enumerate() {
        if let Some(id) = entry.requires_entry {
            let parent = *ids.get(id).ok_or(Error::BadManifest)?;
            dependents[parent].push(i);
        } else {
            ready.push(i);
        }
    }
    let mut visited = 0;
    while let Some(i) = ready.pop() {
        visited += 1;
        for &j in &dependents[i] {
            if result[i].choices.is_empty() && !result[j].choices.is_empty() {
                result[j].choices.clear();
                result[j].refused.push(("", Error::Dependency));
            }
            ready.push(j);
        }
    }
    if visited != result.len() {
        return Err(Error::BadManifest);
    }
    Ok(result)
}
