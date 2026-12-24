//! # Probe::VSIX: the VSIX archive layout the extension installer reads and writes
//!
//! ## Contract
//!
//! - `PayloadPrefix::Const:&str`: the top-level directory every VSIX payload entry
//!   lives under (`extension/`).
//! - `ManifestEntry::Const:&str`: the manifest path inside a VSIX
//!   (`extension/package.json`).
//! - `MUST` be the one owner of the archive layout; Mountain's
//!   `ExtensionManagement::VSIXInstaller` and
//!   `IPC::WindServiceHandlers::Extension::ExtensionZIP` read it.
//!
//! ## Limits
//!
//! - Holds the layout only; archive reading/writing stays in the consumers.
//!
//! Because: the reader and the writer had separate copies of the same layout
//! strings; one owner keeps them in step.

/// The top-level directory every VSIX payload entry lives under.
pub mod PayloadPrefix;

/// The manifest path inside a VSIX archive.
pub mod ManifestEntry;
