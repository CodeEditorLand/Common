//! # Common::Probe::ExtensionScan: extension scanner policy tables
//!
//! ## Contract
//!
//! - `DenyList:&[&str]`: top-level directory names under an extensions root
//!   that are never extensions themselves (build output, shared deps, test
//!   fixtures).
//! - `TestOnlyExtensions:&[&str]`: extension directory names that only serve
//!   the upstream VS Code test harness and are excluded unless the `Test`
//!   switch is enabled.
//! - `BuiltinScanPaths:&[&str]`: ordered executable-relative suffixes of the
//!   built-in extension scan paths; each row is also exported as its own named
//!   constant so consumers never re-type the literal.
//! - `ExtensionsDirectoryName`, `LegacyUserRoot`: the shared path segments
//!   every extension-root join uses.
//! - `TestEnvKey`, `SkipEnvKey`, `ShipEnvKey`, `LodgeEnvKey`, `ExtendEnvKey`,
//!   `ProbeEnvKey`: the environment keys the extension scanner and scan-path
//!   configurator read; `EnabledValues` and `IsEnabled` own the truthy switch
//!   values (`1`, `true`).
//! - `MUST` match directory names by exact equality and switches by exact value
//!   equality (mechanism: slice iteration and `str` comparison).
//!
//! ## Limits
//!
//! - Static policy only: no filesystem access, normalisation or platform
//!   awareness.
//! - Does not decide which built-in paths exist; consumers keep their
//!   `exists`/`is_dir` guards.
//!
//! Because: the deny list, test-only set, built-in scan paths and env keys
//! were hand-copied in Mountain's `Scanner` and `ScanPathConfigure`; one
//! shared table keeps every Element reading the same rows.

/// Top-level directory names never treated as extensions.
pub const DenyList:&[&str] =
	&["types", "out", "node_modules", "test", ".vscode-test", ".git"];

/// Extensions that only serve the upstream VS Code test harness.
pub const TestOnlyExtensions:&[&str] = &[
	"vscode-api-tests",
	"vscode-test-resolver",
	"vscode-colorize-tests",
	"vscode-colorize-perf-tests",
	"vscode-notebook-tests",
];

/// Directory name every extensions root is joined with.
pub const ExtensionsDirectoryName:&str = "extensions";

/// Legacy pre-FIDDEE user root under `$HOME`.
pub const LegacyUserRoot:&str = ".land";

/// Executable-relative path of the canonical Tauri bundle resources layout.
pub const StaticApplicationPath:&str =
	"../Resources/Static/Application/extensions";

/// Executable-relative path of the bundle's `Static/extensions` layout
/// (`bundle.resources` maps `extensions` there in the Land Tauri config).
pub const StaticExtensionsPath:&str = "../Resources/Static/extensions";

/// Executable-relative path of the legacy flat resources layout.
pub const ResourcesPath:&str = "../Resources/extensions";

/// Executable-relative path of the VS Code-style app resources layout.
pub const ResourcesAppPath:&str = "../Resources/app/extensions";

/// Executable-relative path of the monorepo Sky Target built-in tree.
pub const SkyTargetPath:&str =
	"../../../Sky/Target/Static/Application/extensions";

/// Executable-relative path of the VS Code dependency checkout extensions.
pub const DependencyPath:&str =
	"../../../../Dependency/Microsoft/Dependency/Editor/extensions";

/// Ordered built-in executable-relative scan paths.
pub const BuiltinScanPaths:&[&str] = &[
	StaticApplicationPath,
	StaticExtensionsPath,
	ResourcesPath,
	ResourcesAppPath,
	ExtensionsDirectoryName,
	SkyTargetPath,
	DependencyPath,
];

/// Environment key enabling test-only extensions.
pub const TestEnvKey:&str = "Test";

/// Environment key skipping all built-in scan paths.
pub const SkipEnvKey:&str = "Skip";

/// Environment key overriding the built-in scan paths with one directory.
pub const ShipEnvKey:&str = "Ship";

/// Environment key overriding the user-scope extensions root.
pub const LodgeEnvKey:&str = "Lodge";

/// Environment key adding platform-separated extra scan paths.
pub const ExtendEnvKey:&str = "Extend";

/// Environment key adding a development extensions path.
pub const ProbeEnvKey:&str = "Probe";

/// Values of a switch environment key that mean enabled.
pub const EnabledValues:&[&str] = &["1", "true"];

/// Whether the switch environment key `Key` is set to an enabled value.
pub fn IsEnabled(Key:&str) -> bool {
	match std::env::var(Key) {
		Ok(Value) => EnabledValues.contains(&Value.as_str()),

		Err(_) => false,
	}
}
