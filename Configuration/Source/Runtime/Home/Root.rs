//! # Home::Root: The `Element/Common` root directory

/// The `Element/Common` root directory.
pub fn Fn() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

use std::path::{Path, PathBuf};
