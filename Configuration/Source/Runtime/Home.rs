//! # Common::Home: the Common crate's own location
//!
//! ## Contract
//!
//! - `Root::Fn() -> &'static Path`: returns `env!("CARGO_MANIFEST_DIR")`.
//! - `Source::Fn() -> PathBuf`: returns
//!   `Root::Fn().join("Configuration").join("Source::Fn")`.
//!
//! ## Limits
//!
//! - Nothing: compile-time path constants only; does not verify the paths exist
//!   on disk.

/// The `Element/Common` root directory.
pub mod Root;

/// The `Element/Common/Configuration/Source` directory.
pub mod Source;
