//! # Probe::ExtensionScan::Path: extension-root path segments and built-in scan paths
//!
//! ## Contract
//!
//! - Declares two category routers and re-exports each so `Path::<Child>` keeps
//!   naming every path leaf directly:
//!   - `Builtin`: `ExtensionsDirectoryName`, `ExecutableStaticExtensionsPath`,
//!     `ExecutableStaticApplicationPath`, `StaticApplicationPath`,
//!     `StaticExtensionsPath`, `ResourcesPath`, `ResourcesAppPath`,
//!     `SkyTargetPath`, `DependencyPath` and `BuiltinScanPaths` (the directory
//!     segment every extensions root joins and the ordered built-in scan
//!     paths).
//!   - `Legacy`: `LegacyUserRoot` (the pre-FIDDEE user root under `$HOME`).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its value.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Builtin;

pub mod Legacy;

pub use Builtin::*;

pub use Legacy::*;
