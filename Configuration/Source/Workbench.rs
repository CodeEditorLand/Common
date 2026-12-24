//! # Library::Workbench: workspace-facing service contracts

/// File system read, write, watch, and directory operations.
pub mod FileSystem;

/// Inter-process communication channel registry, events, and provider trait.
pub mod IPC;

/// Keybinding resolution and management service.
pub mod Keybinding;

/// Language feature provider registry (completions, hover, go-to-def, etc.).
pub mod LanguageFeature;

/// Language-model, tool, embedding and MCP server definition contract.
pub mod LanguageModel;

/// Localization (`l10n`) bundle and translation contract.
pub mod Localization;

/// Notebook document lifecycle and notebook provider contract.
pub mod Notebook;

/// Output channel management for logging and display surfaces.
pub mod Output;

/// Progress-reporting contract (`window.withProgress`).
pub mod Progress;

/// Workspace text search service contract.
pub mod Search;

/// Secret storage (get, store, delete) service contract.
pub mod Secret;
