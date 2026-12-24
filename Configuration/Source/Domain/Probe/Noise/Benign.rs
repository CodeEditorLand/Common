//! # Common::Probe::Benign: the optional-probe substrings an ENOENT on is noise
//!
//! ## Contract
//!
//! - `Table::Const:&[&str]`: the path substrings an `ENOENT` probe on which is benign
//!   noise, outside the agent and prompt family (those come from Rest's
//!   `promptLocations` fact through the generated `AgentDirectories` table).
//! - `Fn::Fn(Path:&str) -> bool`: `true` when the `/`-normalised form of `Path`
//!   (backslashes replaced by `/`) contains any substring in `Table::Const`.
//! - `MUST` substring match on the `/`-normalised path only: no filesystem
//!   access and no platform awareness beyond separator normalisation
//!   (mechanism: `str::replace` then `str::contains`).
//!
//! ## Limits
//!
//! - Does not include the agent and prompt paths; the generated
//!   `AgentDirectories::Benign` table owns those, and its caller compares its
//!   rows against the same `/`-normalised path.
//! - Separator normalisation is the only platform handling: case, `.`/`..`,
//!   symlinks and Unicode normalisation are not folded.
//! - The list is static; paths outside it return `false`.
//!
//! Because: the same probe paths (workspace files, profile files, logs,
//! external-editor bundles, vim state) were listed in Mountain alone; a shared
//! table lets every Element classify the same probes.

/// Path substrings recognised as optional probes, outside the agent family.
pub mod Table;

/// Whether `Path` contains any substring listed as an optional probe.
///
/// Incoming paths are normalised to `/` separators first, so a Windows
/// `\`-separated probe path matches the same slash-based `Table::Const` row.
pub mod Fn;

#[cfg(test)]
mod tests;
