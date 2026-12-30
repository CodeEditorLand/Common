//! # Environment::Keys::Shell: The shell variables the build system owns, in run-merge order

/// The shell variables the build system owns, in run-merge order.
pub const Const:&[&str] = &[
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
