//! # Library::Contract: service contracts (alphabetical)
//!
//! ## Contract
//!
//! - Declares the `Service` and `Editor` category routers and re-exports their
//!   children, so every original path (`Contract::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! ## Categories
//!
//! - `Service` groups `Authentication`, `Chat`, `Command`, `Comments`,
//!   `Configuration` and `ExtensionManagement`.
//! - `Editor` groups `CustomEditor`, `Debug`, `Decoration`, `Diagnostic` and
//!   `Document`.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Service;

pub mod Editor;

pub use Service::*;

pub use Editor::*;
