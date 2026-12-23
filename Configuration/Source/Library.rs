//! # Common::Library: the Common crate root and its module declarations
//!
//! ## Contract
//!
//! - Crate root: declares every Common module - `Template`, `Assembly`,
//!   `Build`, `Effect`, `Environment`, `Error`, `Utility`, the service
//!   contracts, `Transport`, `Telemetry`, `Home`, `Agent`, `Probe`, `Profile`,
//!   `Surface` and `DTO` - and sets the crate-root attributes.
//! - `MUST` keep the house-style `allow` list crate-wide: identifiers are
//!   PascalCase and `clippy::single_match` is expected in every module.
//! - `MUST NOT` define a concrete backend here: the crate declares contracts,
//!   traits and DTOs only (mechanism: declaration file).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child module owns its
//!   behaviour and refusals.
//!
//! Crate root: this file declares every Common module and owns the crate-root
//! attributes; no child definition lives here.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Common's local `C!` lexeme for string-keyed metadata maps and the
/// `InvalidArgument` refusal.
#[macro_use]
pub mod Template;

/// The Common Element's Composite assembly declaration.
pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

/// Bundler-facing build metadata (the shared define vocabulary).
pub mod Build;

/// Declarative effect namespace (`Action`, `Execute`, `RunTime`).
pub mod Effect;

/// Capability-provider trait (dependency injection root).
pub mod Environment;

/// Domain-specific error types (`Error::Common::Enum`) with structured context.
pub mod Error;

/// Shared serialization helpers used across the crate.
pub mod Utility;

// --- Service Contracts (alphabetical) ---

/// Authentication provider registration and session lifecycle contract.
pub mod Authentication;

/// Chat participant and chat session provider contract.
pub mod Chat;

/// Command registration, execution, and lifecycle management service.
pub mod Command;

/// Comment controller and comment thread contract.
pub mod Comments;

/// Application configuration (get, inspect, update) service contract.
pub mod Configuration;

/// Custom editor provider for domain-specific editor surfaces.
pub mod CustomEditor;

/// Debug service contract (sessions, breakpoints, DAP messages).
pub mod Debug;

/// File decoration provider contract.
pub mod Decoration;

/// Diagnostic manager for tracking and clearing document diagnostics.
pub mod Diagnostic;

/// Document lifecycle service (open, save, apply changes).
pub mod Document;

/// Extension management service (install, uninstall, query extensions).
pub mod ExtensionManagement;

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

/// Source control management provider contract.
pub mod SourceControlManagement;

/// Status bar entry provider for custom status bar items.
pub mod StatusBar;

/// Persistent key-value storage service contract.
pub mod Storage;

/// Workspace synchronization provider contract.
pub mod Synchronization;

/// Task provider registration and task execution contract.
pub mod Tasks;

/// Terminal creation and lifecycle management service.
pub mod Terminal;

/// Test controller provider for running and managing tests.
pub mod Testing;

/// Tree view provider for sidebar tree data sources.
pub mod TreeView;

/// User interface dialogs, messages, quick pick, and input box.
pub mod UserInterface;

/// URI handler and external-URI-opener contract.
pub mod UriHandler;

/// Webview creation and lifecycle management service.
pub mod Webview;

/// Window, editor-tab, tab-group and terminal-surface contract.
pub mod Window;

/// Workspace provider (folders, edits, trust, file opening).
pub mod Workspace;

// --- Transport Layer ---
/// Transport-agnostic communication abstractions (gRPC, IPC, WASM).
pub mod Transport;

// --- Telemetry ---
/// Shared OTLP emit module. Used by every Rust sidecar (Air, Echo,
/// Rest, Grove, Mist, SideCar). Mountain keeps its own compile-time
/// constants under `Binary/Build/Telemetry/*`.
pub mod Telemetry;

/// Compile-time location of the Common crate (`Root`, `Source`).
pub mod Home;

/// The single surface identity and path owner (id grammar, tree roots).
pub mod Surface;

/// The agent and prompt paths VS Code probes (one table, switchable rows).
pub mod Agent;

/// The optional-probe and third-party tool-state decisions.
pub mod Probe;

/// Common's custom export dialect.
pub mod Export;

/// The user-data profile layout VS Code expects.
pub mod Profile;

/// The Sky shell variants mapped onto Wind's route catalog.
pub mod RouteShell;

/// VS Code's lifecycle phases reflected from its `LifecyclePhase` enum.
pub mod LifecyclePhase;

/// The config entries reflected from Mountain's Tauri configuration.
pub mod TauriConfig;

// --- Workspace Edit DTO ---
/// A serializable batch of changes across the workspace.
pub mod DTO;
