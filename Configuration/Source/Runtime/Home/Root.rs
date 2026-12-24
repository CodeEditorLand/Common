//! # Home::Root: The `Element/Common` root directory

use std::path::{Path, PathBuf};

/// The `Element/Common` root directory.
pub fn Fn() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }
