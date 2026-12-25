//! # Common::Probe::Ignore: the default ignored-path patterns for indexing
//!
//! ## Contract
//!
//! - `Watch::Const:&[&str]`: the default ignored-path substrings Air's file
//!   watcher tests against the lossy path.
//! - `Scan::Const:&[&str]`: the default exclude-name patterns Air's directory
//!   scanner publishes; it equals `Watch::Const` without the editor scratch
//!   patterns `*.swp` and `*.tmp`.
//! - `MUST` be the one owner of the default ignored names; Air's
//!   `Watch::Const::GetDefaultIgnoredPatterns` and
//!   `ScanDirectory::GetDefaultExcludePatterns` read these tables, never
//!   re-list (mechanism: both consumers map the table rows to owned strings).
//!
//! ## Limits
//!
//! - The tables are static; user-supplied patterns are the caller's concern.
//! - Matching semantics (substring in `ShouldWatchPath`, name/glob in
//!   `MatchesPattern`) belong to the consumers, not this table.
//! - `Watch::Const` and `Scan::Const` are separate tables because `Scan::Const`
//!   omits the two scratch patterns; keep them in sync when either changes.
//!
//! Because: Air's watcher and scanner each carried a hand-copied default ignore
//! list; one shared table keeps the two from drifting.

/// Default ignored-path substrings for the file watcher.
pub mod Watch;

/// Default exclude-name patterns for the directory scanner.
pub mod Scan;
