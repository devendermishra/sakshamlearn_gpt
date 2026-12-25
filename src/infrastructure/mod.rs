//! Adapters for local storage and device services.
pub(crate) mod clock;
pub(crate) mod platform;
pub(crate) mod storage;
#[cfg(test)]
mod storage_tests;
pub(crate) mod writer;
