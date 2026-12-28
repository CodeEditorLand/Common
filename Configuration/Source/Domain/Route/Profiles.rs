//! # Route::Profiles: build profiles mapped onto presets

/// Every existing build profile mapped onto a preset (never discarded).
///
/// The one authored table: Mountain's route lookups import it directly, Vine's
/// `Route::Table::Profiles` and Water's
/// `Policy::Surface::RouteRecord::Constants::Profiles` re-export it; Maintain's
/// `Build::Resolution::Route::Parse` reads this file. Mountain's
/// `Test/RouteGenerated.rs` proves the rows equal Water's generated
/// `Kind: "Profile"` rows in `Generated::Index::Route::ROUTES`.
pub const Const:[(&str, &str); 39] = [
	// Existing profiles.
	("bundler-preparation", "Bundled"),

	("debug", "Sidecar"),

	("debug-bundled-all", "Bundled"),

	("debug-browser-bundled", "WorkerBrowser"),

	("debug-electron", "Electron"),

	("debug-electron-bundled", "Electron"),

	("debug-mountain", "Sidecar"),

	("debug-sessions-bundled", "Bundled"),

	("debug-workbench-bundled", "Bundled"),

	("production", "Sidecar"),

	("release", "Sidecar"),

	("web-browser", "ServerBrowser"),

	// Profiles from `Land/.vscode/land-config.json` not listed above
	// (Maintain `Build/Route` lifts them here so none is discarded).
	("oxc-bundle", "Bundled"),

	("swc-bundle", "Bundled"),

	// Proposed route profiles (Variants note).
	("debug-bundled", "Bundled"),

	("debug-embedded", "Embedded"),

	("debug-headless", "Headless"),

	("debug-ipc", "IPC"),

	("debug-minimal", "Minimal"),

	("debug-remote", "Remote"),

	("debug-server", "Server"),

	("debug-sidecar", "Sidecar"),

	("debug-sky", "Sky"),

	("debug-static", "Static"),

	("debug-vine-grpc", "VinegRPC"),

	("debug-vine-grpc-web", "VinegRPCWeb"),

	("debug-worker", "Worker"),

	("production-bundled", "Bundled"),

	("production-embedded", "Embedded"),

	("production-headless", "Headless"),

	("production-ipc", "IPC"),

	("production-minimal", "Minimal"),

	("production-remote", "Remote"),

	("production-server", "Server"),

	("production-sidecar", "Sidecar"),

	("production-sky", "Sky"),

	("production-worker", "Worker"),

	("release-embedded", "Embedded"),

	("release-ipc", "IPC"),
];
