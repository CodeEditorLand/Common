//! # Environment::Keys: the shared environment-key vocabulary
//!
//! ## Contract
//!
//! - `Caller:&[&str]`: the caller variables the shell re-applies after every
//!   `.env.Land*` file, in `Codegen::Product::Environment` order.
//! - `Shell:&[&str]`: the shell variables the build system owns and merges into
//!   the run environment, in `Run::Environment::Resolve` order.
//! - `Build:&[&str]`: the variables that belong to the build system, in
//!   `Build::CLI` order.
//! - `PlistSkip:&[&str]`: the build-time keys that must not leak into the
//!   bundle's `LSEnvironment`, in `Build::Environment::Plist` order.
//! - `MUST` keep every environment-key vocabulary in this one table: consumers
//!   reference these consts and never re-list the names (mechanism: shared
//!   `const` slices).
//!
//! ## Limits
//!
//! - Does not parse or validate an environment; `Compositional::Environment`
//!   owns the parser and the merge.
//! - Does not decide which values are valid; each consumer owns its policy.
//!
//! Because: four Maintain modules read the same key vocabulary; one owner keeps
//! the membership and order from drifting.

/// The caller variables the shell re-applied after every file.
pub const Caller:&[&str] = &[
	"Disable",
	"DisableUIFixes",
	"Trace",
	"Record",
	"Inspect",
	"Smoke",
	"Pack",
	"Boot",
	"Pick",
	"Require",
	"Ship",
	"Lodge",
	"Extend",
	"Probe",
	"Skip",
	"Mute",
	"Wire",
	"Install",
	"Authorize",
	"Beam",
	"Report",
	"Throttle",
	"Buffer",
	"Batch",
	"Cap",
	"Replay",
	"Ask",
	"Brand",
	"Pipe",
	"Emit",
	"Capture",
	"LandIsProduction",
];

/// The shell variables the build system owns, in run-merge order.
pub const Shell:&[&str] = &[
	"Bundle",
	"Clean",
	"Compile",
	"Debug",
	"Dependency",
	"BrowserProxy",
	"NODE_ENV",
	"NODE_VERSION",
	"NODE_OPTIONS",
	"RUST_LOG",
	"AIR_LOG_JSON",
	"AIR_LOG_FILE",
	"Level",
	"HOT_RELOAD",
	"WATCH",
	"LIVE_RELOAD_PORT",
];

/// The variables that belong to the build system, in build-filter order.
pub const Build:&[&str] = &[
	"Bundle",
	"CargoFeatures",
	"Clean",
	"CocoonEsbuildDefine",
	"Compile",
	"Debug",
	"Dependency",
	"BrowserProxy",
	"NODE_ENV",
	"NODE_VERSION",
	"NODE_OPTIONS",
	"RUST_LOG",
	"AIR_LOG_JSON",
	"AIR_LOG_FILE",
	"Level",
	"Name",
	"Prefix",
];

/// The build-time keys that must not leak into the bundle's `LSEnvironment`.
pub const PlistSkip:&[&str] =
	&["CargoFeatures", "CocoonEsbuildDefine", "NODE_ENV"];
