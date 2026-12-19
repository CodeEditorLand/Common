//! # Common::Home: the Common crate's own location
//!
//! ## Contract
//!
//! - `Root() -> &'static Path`: returns `env!("CARGO_MANIFEST_DIR")`.
//! - `Source() -> PathBuf`: returns
//!   `Root().join("Configuration").join("Source")`.
//!
//! ## Limits
//!
//! - Nothing: compile-time path constants only; does not verify the paths exist
//!   on disk.

use std::path::{Path, PathBuf};

/// The `Element/Common` root directory.
pub fn Root() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

/// The `Element/Common/Configuration/Source` directory.
pub fn Source() -> PathBuf { Root().join("Configuration").join("Source") }
