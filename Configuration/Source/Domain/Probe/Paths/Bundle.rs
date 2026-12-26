//! # Common::Probe::Bundle: the executable-relative bundled extension roots
//!
//! ## Contract
//!
//! - `Table:&[&str]`: paths relative to the Mountain executable's parent
//!   directory (`extensions`, `../Resources/extensions`, ...) that hold the
//!   built-in extension roots shipped inside the `.app` bundle.
//! - `MUST` each row be joined to the executable parent with `Path::join`
//!   (mechanism: the consumer joins, canonicalises, then compares prefixes).
//!
//! ## Limits
//!
//! - Relative to the executable, not `$HOME`; does not cover debug-profile
//!   `Sky/Target` layouts (see `Common::Probe::Segment`).
//!
//! Because: `PathSecurity` built the bundle root list by hand; one shared table
//! names the decision for every Element.

/// Executable-parent-relative bundled extension roots.
pub const Table:&[&str] = &[
	"extensions",

	"../Resources/extensions",

	"../Resources/app/extensions",

	// Canonical bundle layout: tauri.conf.json maps Sky's
	// Static/Application/extensions into
	// Contents/Resources/Static/Application/extensions.
	"../Resources/Static/Application/extensions",
];
