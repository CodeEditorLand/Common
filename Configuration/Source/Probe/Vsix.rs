//! # Probe::Vsix: the VSIX archive layout the extension installer reads and writes
//!
//! ## Contract
//!
//! - `PayloadPrefix:&str`: the top-level directory every VSIX payload entry
//!   lives under (`extension/`).
//! - `ManifestEntry:&str`: the manifest path inside a VSIX
//!   (`extension/package.json`).
//! - `MUST` be the one owner of the archive layout; Mountain's
//!   `ExtensionManagement::VsixInstaller` and
//!   `IPC::WindServiceHandlers::Extension::ExtensionZip` read it.
//!
//! ## Limits
//!
//! - Holds the layout only; archive reading/writing stays in the consumers.
//!
//! Because: the reader and the writer had separate copies of the same layout
//! strings; one owner keeps them in step.

/// The top-level directory every VSIX payload entry lives under.
pub const PayloadPrefix:&str = "extension/";

/// The manifest path inside a VSIX archive.
pub const ManifestEntry:&str = "extension/package.json";
