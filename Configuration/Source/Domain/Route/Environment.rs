//! # Route::Environment: the canonical route environment key constants and default route
//!
//! ## Contract
//!
//! - `Route`, `Profile`, `Shell`, `Workbench`, `ExtensionHost`, `Transport` and
//!   `Compile` are the one authored spellings of the route environment keys;
//!   `Default` is the default route preset (`Sidecar`); `ALL` lists the seven
//!   keys in canonical order.
//! - Vine `Route::Env::*`, Mountain route resolution, Maintain build plan/route
//!   output/apply shell/manual, Rest serve gate and KnowledgeDCE read these
//!   constants instead of repeating literals.
//! - `MUST` keep the shipped spellings verbatim.
//!
//! ## Limits
//!
//! - Constants only; environment reading, resolution and validation stay with
//!   the route owners.

/// Environment key naming the route (`Server`, `Sidecar`, `IPC`, ...).
pub const Route: &str = "LandRoute";

/// Environment key naming a build profile mapped onto a route preset.
pub const Profile: &str = "LandProfile";

/// Environment key naming the shell dimension.
pub const Shell: &str = "LandShell";

/// Environment key naming the workbench dimension.
pub const Workbench: &str = "LandWorkbench";

/// Environment key naming the extension-host dimension.
pub const ExtensionHost: &str = "LandExtensionHost";

/// Environment key naming the transport dimension.
pub const Transport: &str = "LandTransport";

/// Environment key naming the compile dimension.
pub const Compile: &str = "LandCompile";

/// The default route preset when no route/profile names one.
pub const Default: &str = "Sidecar";

/// Every canonical route environment key in declaration order.
pub const ALL: &[&str] =
	&[Route, Profile, Shell, Workbench, ExtensionHost, Transport, Compile];
