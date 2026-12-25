//! # Probe::ExtensionScan::Path::Builtin: built-in extension scan path segments
//!
//! ## Contract
//!
//! - Declares the `Builtin` children of `Path`: `ExtensionsDirectoryName`,
//!   `ExecutableStaticExtensionsPath`, `ExecutableStaticApplicationPath`,
//!   `StaticApplicationPath`, `StaticExtensionsPath`, `ResourcesPath`,
//!   `ResourcesAppPath`, `SkyTargetPath`, `DependencyPath` and
//!   `BuiltinScanPaths`; each is read from `Path/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the values.

/// Directory name every extensions root is joined with.
#[path = "ExtensionsDirectoryName.rs"]
pub mod ExtensionsDirectoryName;

/// Executable-relative path of the portable package's `Static/extensions`
/// root (`Mountain.exe` sits in `app/` beside `Static/`).
#[path = "ExecutableStaticExtensionsPath.rs"]
pub mod ExecutableStaticExtensionsPath;

/// Executable-relative path of the portable package's canonical
/// `Static/Application/extensions` root.
#[path = "ExecutableStaticApplicationPath.rs"]
pub mod ExecutableStaticApplicationPath;

/// Executable-relative path of the canonical Tauri bundle resources layout.
#[path = "StaticApplicationPath.rs"]
pub mod StaticApplicationPath;

/// Executable-relative path of the bundle's `Static/extensions` layout
/// (`bundle.resources` maps `extensions` there in the Land Tauri config).
#[path = "StaticExtensionsPath.rs"]
pub mod StaticExtensionsPath;

/// Executable-relative path of the legacy flat resources layout.
#[path = "ResourcesPath.rs"]
pub mod ResourcesPath;

/// Executable-relative path of the VS Code-style app resources layout.
#[path = "ResourcesAppPath.rs"]
pub mod ResourcesAppPath;

/// Executable-relative path of the monorepo Sky Target built-in tree.
#[path = "SkyTargetPath.rs"]
pub mod SkyTargetPath;

/// Executable-relative path of the VS Code dependency checkout extensions.
#[path = "DependencyPath.rs"]
pub mod DependencyPath;

/// Ordered built-in executable-relative scan paths.
#[path = "BuiltinScanPaths.rs"]
pub mod BuiltinScanPaths;
