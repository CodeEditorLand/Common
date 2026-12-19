//! # Common::Home: the Common crate's own location
//!
//! ## What this is
//!
//! Compile-time root of the `Common` package (`env!("CARGO_MANIFEST_DIR")`), so
//! dependants never rebuild its path from their own manifest directory.
//!
//! ## What it refuses
//!
//! - Nothing: compile-time constants only.

use std::path::{Path, PathBuf};

/// The `Element/Common` root directory.
pub fn Root() -> &'static Path {
	Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The `Element/Common/Configuration/Source` directory.
pub fn Source() -> PathBuf {
	Root().join("Configuration").join("Source")
}
