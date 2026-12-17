//! # UserInterface DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the UserInterface
//! service: dialogs, messages, quick picks, input boxes and severity; it
//! declares the `DTO` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each child owns its
//!   shape and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for dialog window options (title, buttons, detail).
pub mod Dialog;

/// DTO for file dialog filter definitions.
pub mod FileFilter;

/// DTO for input box options (prompt, placeholder, validation).
pub mod InputBox;

/// DTO for message dialog options (type, buttons, detail).
pub mod Message;

/// Enum for message severity (Info, Warning, Error).
pub mod Severity;

/// DTO for open-file dialog options (canSelectFiles, canSelectFolders).
pub mod OpenDialog;

/// DTO for a single quick pick item.
pub mod QuickPickItem;

/// DTO for quick pick options (placeholder, matchOnDescription).
pub mod QuickPick;

/// DTO for save-file dialog options (defaultUri, filters).
pub mod SaveDialog;
