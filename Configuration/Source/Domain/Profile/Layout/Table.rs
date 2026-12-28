//! # Profile::Layout::Table: the one typed path-row table and its projections
//!
//! ## Contract
//!
//! - `Rows::All`: the one typed path-layout table (storage, runtime, build,
//!   manifest and test-output rows).
//! - `Dirs::Const`, `Files::Const` and `Resources::Const`: startup directory,
//!   seed-file and default-profile resource tables projected from `Rows::All`
//!   (no second literal).
//!
//! ## Limits
//!
//! - Tables are relative fragments; consumers join the matching base.

/// the one typed path-layout table
pub mod Rows;

/// The app-data-relative directories created at startup.
pub mod Dirs;

/// The app-data-relative files seeded with their default content when absent.
pub mod Files;

/// The default-profile JSON resource keys paired with their app-data-relative
/// paths.
pub mod Resources;
