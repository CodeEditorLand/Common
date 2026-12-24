//! # UserInterface::DTO::Dialogs: dialog, message and file-filter DTOs
//!
//! ## Contract
//!
//! - Declares the `Dialogs` children of `DTO`: `Dialog`, `FileFilter`,
//!   `Message`, `Severity`, `OpenDialog` and `SaveDialog`; each is read from
//!   `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// DTO for dialog window options (title, buttons, detail).
#[path = "Dialog.rs"]
pub mod Dialog;

/// DTO for file dialog filter definitions.
#[path = "FileFilter.rs"]
pub mod FileFilter;

/// DTO for message dialog options (type, buttons, detail).
#[path = "Message.rs"]
pub mod Message;

/// Enum for message severity (Info, Warning, Error).
#[path = "Severity.rs"]
pub mod Severity;

/// DTO for open-file dialog options (canSelectFiles, canSelectFolders).
#[path = "OpenDialog.rs"]
pub mod OpenDialog;

/// DTO for save-file dialog options (defaultUri, filters).
#[path = "SaveDialog.rs"]
pub mod SaveDialog;
