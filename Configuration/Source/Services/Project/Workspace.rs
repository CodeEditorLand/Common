//! # Workspace: the workspace service contract
//!
//! ## Contract
//!
//! - Declares the `Workspace` namespace and its children: the `Provider` and
//!   `EditApplier` traits, and the effect constructors `ApplyEdit`,
//!   `ConfigurationPath`, `FindFiles`, `FolderInfo`, `FoldersInfo`, `Name`,
//!   `OpenFile`, `RequestTrust` and `Trusted`.
//! - Declares the `DTO` child owning the typed workspace-folder,
//!   file-operation, text-diff and `findFiles2` shapes.
//! - Declares the `Queries` category (`Provider`, `DTO`, `ConfigurationPath`,
//!   `FindFiles`, `FolderInfo`, `FoldersInfo`, `Name`, `OpenFile`) and the
//!   `Effects` category (`ApplyEdit`, `EditApplier`, `RequestTrust`,
//!   `Trusted`); each category router declares its children from
//!   `Workspace/<Child>.rs`.
//! - Public re-export contract: `pub use Queries::*;`, `pub use Effects::*;`
//!   preserve every old path `Workspace::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Workspace::Provider` and
//!   `Workspace::EditApplier` own their contracts and refusals.
//!
//! Schema index: `Workspace` declares the `Workspace` namespace and its
//! categories.

pub mod Queries;

pub mod Effects;

pub use Queries::*;

pub use Effects::*;
