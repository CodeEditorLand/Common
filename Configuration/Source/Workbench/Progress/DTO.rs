//! # Progress::DTO: progress data transfer objects
//!
//! ## Contract
//!
//! - `ProgressLocation::DTOProgressLocation`: fixed discriminant enum mirroring
//!   VS Code's `ProgressLocation::DTOProgressLocation`.
//! - `ProgressOptions::DTOProgressOptions`: serializable progress options,
//!   fields serialised `camelCase`.
//! - `MUST NOT` renumber `ProgressLocation::DTOProgressLocation`: Cocoon reads
//!   the discriminant as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate the progress title or `cancellable` flag: the host owns
//!   presentation and cancellation.

/// Where progress is shown.
pub mod ProgressLocation;

/// Options for a progress operation.
pub mod ProgressOptions;
