use crate::{
    Error, Result,
    negotiation::{Candidate, Path, Pin},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Disabled,
    Enabled,
    Running,
    Revoked,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    InputsOnly,
    SelectedRead,
    SelectedReadAndPropose,
}

pub struct Installed {
    binding: Candidate,
    state: State,
    generation: Rc<()>,
    active: Option<Rc<()>>,
}

pub struct Run {
    identity: Rc<()>,
}

impl Installed {
    pub fn install(binding: Candidate) -> Self {
        Self {
            binding,
            state: State::Disabled,
            generation: Rc::new(()),
            active: None,
        }
    }
    pub(crate) fn matches<T: 'static>(&self) -> bool {
        self.binding.author == Some(std::any::TypeId::of::<T>())
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn pin(&self) -> &Pin {
        self.binding.pin()
    }
    pub fn enable(&mut self, consent: Consent) -> Result<()> {
        if !matches!(self.state, State::Disabled | State::Revoked) {
            return Err(Error::InvalidTransition);
        }
        if self.pin().variant == crate::negotiation::Variant::Native {
            return Err(Error::Denied);
        }
        let expected = match self.pin().path {
            Path::Check => Consent::SelectedReadAndPropose,
            Path::Graph | Path::Kernel | Path::Data => Consent::InputsOnly,
            Path::Session => return Err(Error::Denied),
        };
        if consent != expected {
            return Err(Error::Denied);
        }
        self.state = State::Enabled;
        Ok(())
    }
    pub(crate) fn live(&self) -> Result<Rc<()>> {
        if !matches!(self.state, State::Enabled | State::Running) {
            return Err(Error::Denied);
        }
        Ok(self.generation.clone())
    }
    pub fn begin(&mut self) -> Result<Run> {
        if self.state != State::Enabled || self.pin().path == Path::Data {
            return Err(Error::InvalidTransition);
        }
        let identity = Rc::new(());
        self.active = Some(identity.clone());
        self.state = State::Running;
        Ok(Run { identity })
    }
    pub fn finish(&mut self, run: Run) -> Result<()> {
        if !self
            .active
            .as_ref()
            .is_some_and(|id| Rc::ptr_eq(id, &run.identity))
        {
            return Err(Error::Retired);
        }
        self.active = None;
        self.state = State::Enabled;
        Ok(())
    }
    fn retire(&mut self, state: State) {
        self.generation = Rc::new(());
        self.active = None;
        self.state = state;
    }
    pub fn disable(&mut self) -> Result<()> {
        self.live()?;
        self.retire(State::Disabled);
        Ok(())
    }
    pub fn revoke(&mut self) -> Result<()> {
        self.live()?;
        self.retire(State::Revoked);
        Ok(())
    }
    pub fn update(&self, target: Candidate) -> Result<Self> {
        if self.state == State::Removed
            || !same_line(self.pin(), target.pin())
            || self.pin().digest == target.pin().digest
        {
            return Err(Error::InvalidTransition);
        }
        let mut new = Self::install(target);
        if self.state == State::Revoked {
            new.state = State::Revoked
        }
        Ok(new)
    }
    pub fn remove(&mut self) -> Result<()> {
        if self.state == State::Removed {
            return Err(Error::InvalidTransition);
        }
        self.retire(State::Removed);
        Ok(())
    }
}

fn same_line(a: &Pin, b: &Pin) -> bool {
    (a.package, a.entry, a.kind, a.version.0) == (b.package, b.entry, b.kind, b.version.0)
}

pub struct Placement {
    pin: Pin,
    generation: Rc<()>,
    undo: Vec<Pin>,
    redo: Vec<Pin>,
}
pub struct Upgrade {
    source: Rc<()>,
    target: Pin,
    grant: Rc<()>,
}

impl Placement {
    pub fn place(installed: &Installed) -> Result<Self> {
        installed.live()?;
        if !matches!(installed.pin().path, Path::Graph | Path::Kernel) {
            return Err(Error::InvalidTransition);
        }
        Ok(Self {
            pin: installed.pin().clone(),
            generation: Rc::new(()),
            undo: vec![],
            redo: vec![],
        })
    }
    pub fn pin(&self) -> &Pin {
        &self.pin
    }
    pub fn resolve(&self, installed: &Installed) -> Result<()> {
        if self.pin() != installed.pin() || installed.state() == State::Removed {
            return Err(Error::MissingPin);
        }
        installed.live().map(drop)
    }
    pub fn preview_upgrade(&self, target: &Installed, declared_sources: &[Pin]) -> Result<Upgrade> {
        if !same_line(self.pin(), target.pin())
            || !declared_sources.contains(self.pin())
            || self.pin() == target.pin()
            || (self.pin.depth && !target.pin().depth)
        {
            return Err(Error::NoMigration);
        }
        Ok(Upgrade {
            source: self.generation.clone(),
            target: target.pin().clone(),
            grant: target.live()?,
        })
    }
    pub fn accept_upgrade(&mut self, review: Upgrade, target: &Installed) -> Result<()> {
        if !Rc::ptr_eq(&self.generation, &review.source)
            || &review.target != target.pin()
            || !Rc::ptr_eq(&review.grant, &target.live()?)
        {
            return Err(Error::Stale);
        }
        self.undo
            .push(std::mem::replace(&mut self.pin, review.target));
        self.generation = Rc::new(());
        self.redo.clear();
        Ok(())
    }
    pub fn undo(&mut self) -> Result<()> {
        let old = self.undo.pop().ok_or(Error::InvalidTransition)?;
        self.redo.push(std::mem::replace(&mut self.pin, old));
        self.generation = Rc::new(());
        Ok(())
    }
    pub fn redo(&mut self) -> Result<()> {
        let new = self.redo.pop().ok_or(Error::InvalidTransition)?;
        self.undo.push(std::mem::replace(&mut self.pin, new));
        self.generation = Rc::new(());
        Ok(())
    }
}

use crate::author::{Pixel, RasterEffect, Window, plan_sample};

pub struct Sample {
    pixels: Pixel,
    placement: Rc<()>,
    grant: Rc<()>,
    attempt: Rc<()>,
}
pub struct Attempt {
    id: Rc<()>,
    expected: Rc<()>,
}
pub trait RasterHost {
    fn window(&self) -> Result<Window>;
    fn stage(&mut self, pixel: Pixel) -> Result<()>;
}
impl Attempt {
    pub fn new(required: &Placement) -> Self {
        Self {
            id: Rc::new(()),
            expected: required.generation.clone(),
        }
    }
    pub fn render<E: RasterEffect + 'static>(
        &self,
        entry: &mut Installed,
        placement: &Placement,
        host: &impl RasterHost,
        params: &E::Params,
    ) -> Result<Sample> {
        placement.resolve(entry)?;
        if entry.pin().path != Path::Graph || !entry.matches::<E>() {
            return Err(Error::Denied);
        }
        entry.binding.validate_output(false)?;
        let grant = entry.live()?;
        let w = host.window()?;
        let run = entry.begin()?;
        let result = plan_sample::<E>(params, &w);
        entry.finish(run)?;
        Ok(Sample {
            pixels: result?,
            placement: placement.generation.clone(),
            grant,
            attempt: self.id.clone(),
        })
    }
    pub fn stage(
        self,
        entry: &Installed,
        placement: &Placement,
        sample: Sample,
        host: &mut impl RasterHost,
    ) -> Result<()> {
        placement.resolve(entry)?;
        if !Rc::ptr_eq(&self.id, &sample.attempt)
            || !Rc::ptr_eq(&self.expected, &sample.placement)
            || !Rc::ptr_eq(&placement.generation, &self.expected)
            || !Rc::ptr_eq(&entry.live()?, &sample.grant)
        {
            return Err(Error::Stale);
        }
        host.stage(sample.pixels)
    }
}
