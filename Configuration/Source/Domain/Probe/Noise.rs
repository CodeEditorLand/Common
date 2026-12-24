//! # Probe::Noise: benign-probe, ignore, OS-info and scratch path policy tables

/// The optional-probe substrings an `ENOENT` on is benign noise.
pub mod Benign;

pub mod Ignore;

/// The read-only POSIX OS-info files extensions probe.
pub mod OSInfo;

/// The platform-conventional scratch roots.
pub mod Scratch;
