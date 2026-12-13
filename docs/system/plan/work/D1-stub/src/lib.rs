#![forbid(unsafe_code)]

pub mod author;
pub mod examples;
pub mod host;
pub mod negotiation;
pub mod review;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    TooLarge,
    BadOutput,
    BadManifest,
    Registry,
    Abi,
    NoSlot,
    Version,
    Extension(negotiation::Feature),
    MissingOutput,
    MissingRoute,
    Dependency,
    MissingPin,
    InvalidTransition,
    Denied,
    Retired,
    Stale,
    Protected,
    DraftFailed,
    NoMigration,
}

pub type Result<T> = std::result::Result<T, Error>;
