//! # Common::Probe::Ignore: the default ignored-path patterns for indexing
//!
//! ## Contract
//!
//! - `Watch:&[&str]`: the default ignored-path substrings Air's file watcher
//!   tests against the lossy path.
//! - `Scan:&[&str]`: the default exclude-name patterns Air's directory scanner
//!   publishes; it equals `Watch` without the editor scratch patterns `*.swp`
//!   and `*.tmp`.
//! - `MUST` be the one owner of the default ignored names; Air's
//!   `Watch::GetDefaultIgnoredPatterns` and
//!   `ScanDirectory::GetDefaultExcludePatterns` read these tables, never
//!   re-list (mechanism: both consumers map the table rows to owned strings).
//!
//! ## Limits
//!
//! - The tables are static; user-supplied patterns are the caller's concern.
//! - Matching semantics (substring in `ShouldWatchPath`, name/glob in
//!   `MatchesPattern`) belong to the consumers, not this table.
//! - `Watch` and `Scan` are separate tables because `Scan` omits the two
//!   scratch patterns; keep them in sync when either changes.
//!
//! Because: Air's watcher and scanner each carried a hand-copied default ignore
//! list; one shared table keeps the two from drifting.

/// Default ignored-path substrings for the file watcher.
pub const Watch:&[&str] = &[
	"node_modules",
	"target",
	".git",
	".svn",
	".hg",
	".bzr",
	"dist",
	"build",
	".next",
	".nuxt",
	"__pycache__",
	"*.pyc",
	".venv",
	"venv",
	"env",
	".env",
	".idea",
	".vscode",
	".DS_Store",
	"Thumbs.db",
	"*.swp",
	"*.tmp",
];

/// Default exclude-name patterns for the directory scanner.
pub const Scan:&[&str] = &[
	"node_modules",
	"target",
	".git",
	".svn",
	".hg",
	".bzr",
	"dist",
	"build",
	".next",
	".nuxt",
	"__pycache__",
	"*.pyc",
	".venv",
	"venv",
	"env",
	".env",
	".idea",
	".vscode",
	".DS_Store",
	"Thumbs.db",
];
