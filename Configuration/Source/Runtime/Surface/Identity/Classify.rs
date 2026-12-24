//! # Surface::Identity::Classify: surface family classification and validation entry points

/// Selects the surface family by prefix; `Other` when no known prefix matches.
pub mod Classify;

/// Validates `Surface` against the grammar and returns its family.
pub mod Check;

/// Whether `Surface` passes `Check::Fn`.
pub mod Valid;
