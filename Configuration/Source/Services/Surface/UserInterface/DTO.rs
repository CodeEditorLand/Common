//! # UserInterface::DTO: Data Transfer Objects for the user interface
//!
//! ## Contract
//!
//! - Declares the `DTO` namespace and its two category routers:
//!   - `Dialogs`: `Dialog`, `FileFilter`, `Message`, `Severity`, `OpenDialog`
//!     and `SaveDialog`.
//!   - `Prompts`: `InputBox`, `QuickPickItem` and `QuickPick`.
//! - Public re-export contract: `pub use Dialogs::*;`, `pub use Prompts::*;`
//!   preserve every old path `DTO::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its shape and
//!   refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

pub mod Dialogs;

pub mod Prompts;

pub use Dialogs::*;

pub use Prompts::*;
