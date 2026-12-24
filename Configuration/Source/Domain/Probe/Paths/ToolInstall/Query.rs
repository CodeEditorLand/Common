//! # Probe::ToolInstall::Query: table lookup, directory resolution and shipped-path helpers

/// Rows belonging to `Tool`, in table (probe) order.
pub mod Rows;

/// Returns `$HOME`, or `None` when unset.
mod Home;

/// Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a
/// `PathBuf`; returns `None` for base-relative rows or a missing `$HOME`.
pub mod Dir;

/// Resolves the first row of `Tool` to a directory.
pub mod FirstDir;

/// Returns the bundled relative path for `ExecutableName`.
pub mod ShippedResource;

/// Returns the sidecar filename for `ExecutableName`.
pub mod ShippedSidecar;
