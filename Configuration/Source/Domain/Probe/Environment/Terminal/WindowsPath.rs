//! # Probe::Terminal::WindowsPath: Windows shell path resolution helpers

/// Reads `Variable`, falling back to `Fallback` when unset.
mod EnvOr;

/// Resolves `Root` from its environment variable, falling back to `Fallback`
/// when unset; `Absolute` ignores `Fallback`.
pub mod WindowsRootPath;

/// Resolves `Row`'s path, using `Fallback` for an unset root environment
/// variable.
pub mod WindowsPathWithFallback;

/// Resolves `Row`'s path, using each root's default fallback.
pub mod WindowsPath;
