//! # Common::Probe::Bundle: the executable-relative bundled extension roots
//!
//! ## Contract
//!
//! - `Table:&[&str]`: paths relative to the Mountain executable's parent
//!   directory (`extensions`, `Static/extensions`, `../Resources/extensions`,
//!   ...) that hold the built-in extension roots shipped inside the portable
//!   package or `.app` bundle.
//! - `MUST` each row be joined to the executable parent with `Path::join`
//!   (mechanism: the consumer joins, canonicalises, then compares prefixes).
//! - `MUST` include the portable package roots (`Static/extensions` and
//!   `Static/Application/extensions`): `ScanPathConfigure` registers them and
//!   the live extension scan reads through `PathSecurity`, which would
//!   otherwise reject the built-in tree as outside the workspace.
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

	// Portable package layout: `Mountain.exe` and `Static/extensions` share
	// the `app` directory. These are the primary built-in roots on Windows
	// and must be trusted before the live scanner reads them.
	super::super::Extensions::ExtensionScan::Path::ExecutableStaticExtensionsPath::Const,

	super::super::Extensions::ExtensionScan::Path::ExecutableStaticApplicationPath::Const,

	// Canonical bundle layouts: `Resources/Static/extensions` and
	// `Resources/Static/Application/extensions` (tauri.conf.json maps Sky's
	// Static/Application/extensions into the latter).
	super::super::Extensions::ExtensionScan::Path::StaticExtensionsPath::Const,

	super::super::Extensions::ExtensionScan::Path::StaticApplicationPath::Const,
];

#[cfg(test)]
#[path = "Bundle/Test.rs"]
mod Test;
