//! ```
//! use x42_typed_files::*;
//! struct Grading;
//! impl Entry for Grading { type Access = (OwnData, ()); }
//! fn run(tx: &mut Tx<Grading>) { tx.apply_preset(&Placement, &Preset).ok(); }
//! ```
//!
//! ```compile_fail
//! use x42_typed_files::*;
//! struct Viewer;
//! impl Entry for Viewer { type Access = (); }
//! fn run(tx: &mut Tx<Viewer>) { tx.apply_preset(&Placement, &Preset).ok(); }
//! ```
//!
//! ```compile_fail
//! use x42_typed_files::*;
//! struct Saver;
//! impl Entry for Saver { type Access = (Save, ()); }
//! fn run(files: &Files<Saver>) { if let Ok(Some(d)) = files.pick_save("out.txt") { let _ = d.read(); } }
//! ```
//!
//! ```compile_fail
//! use x42_typed_files::*;
//! struct Saver;
//! impl Entry for Saver { type Access = (Save, ()); }
//! fn run(files: &Files<Saver>) {
//!     if let Ok(Some(d)) = files.pick_save("out.txt") { let _ = files.create(d); let _ = files.create(d); }
//! }
//! ```
//!
//! ```
//! use x42_typed_files::*;
//! struct Saver;
//! impl Entry for Saver { type Access = (Save, ()); }
//! fn run(files: &Files<Saver>) { if let Ok(Some(d)) = files.pick_save("out.txt") { let _ = files.create(d); } }
//! ```
//!
//! ```
//! use x42_typed_files::*;
//! struct Reader;
//! impl Entry for Reader { type Access = (Save, (Open, ())); }
//! fn run(files: &Files<Reader>) { if let Ok(Some(f)) = files.pick_open("in.txt") { let _ = f.read(); } }
//! ```
//!
//! ```compile_fail
//! use x42_typed_files::*;
//! struct Saver;
//! impl Entry for Saver { type Access = (Save, ()); }
//! fn run(files: &Files<Saver>) { let _ = files.pick_open("in.txt"); }
//! ```
//!
//! ```compile_fail
//! use x42_typed_files::*;
//! fn run(r: &FileRef) { let _ = r.read(); }
//! ```
use std::marker::PhantomData;

pub struct OwnData;
pub struct Open;
pub struct Save;
pub struct Here;
pub struct There<I>(PhantomData<I>);

pub trait Has<Op, I> {}
impl<Op, Rest> Has<Op, Here> for (Op, Rest) {}
impl<Op, Head, Rest, I> Has<Op, There<I>> for (Head, Rest) where Rest: Has<Op, I> {}

pub trait Entry {
    type Access;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Denied,
    StaleHandle,
}

pub struct Placement;
pub struct Preset;

pub struct Tx<E: Entry> {
    entry: PhantomData<E>,
}

impl<E: Entry> Tx<E> {
    pub fn apply_preset<I>(
        &mut self,
        _placement: &Placement,
        _preset: &Preset,
    ) -> Result<(), Refusal>
    where
        E::Access: Has<OwnData, I>,
    {
        Ok(())
    }
}

pub struct FileRef {
    pub name: String,
}

pub struct FileInput {
    bytes: Vec<u8>,
}

impl FileInput {
    pub fn read(&self) -> &[u8] {
        &self.bytes
    }
}

pub struct Destination {
    name: String,
}

pub struct Writer {
    pub name: String,
}

pub struct Files<E: Entry> {
    entry: PhantomData<E>,
}

impl<E: Entry> Files<E> {
    pub fn pick_open<I>(&self, name: &str) -> Result<Option<FileInput>, Refusal>
    where
        E::Access: Has<Open, I>,
    {
        Ok(Some(FileInput {
            bytes: name.as_bytes().to_vec(),
        }))
    }

    pub fn pick_save<I>(&self, name: &str) -> Result<Option<Destination>, Refusal>
    where
        E::Access: Has<Save, I>,
    {
        Ok(Some(Destination {
            name: name.to_string(),
        }))
    }

    pub fn create<I>(&self, destination: Destination) -> Result<Writer, Refusal>
    where
        E::Access: Has<Save, I>,
    {
        Ok(Writer {
            name: destination.name,
        })
    }
}
