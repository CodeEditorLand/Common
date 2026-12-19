//! # Common::Library: abstract core contract for Land
//!
//! ## What this is
//!
//! Every Element depends on Common: it defines the traits, services and DTOs
//! that form the public API contract (Mountain implements them; Wind and Cocoon
//! consume them) — `Effect` (`Action::Struct`), `Environment` (capability
//! provider), `Error`, `Transport`, `DTO` and 20 service domains; declares
//! `Template`, `Assembly` and the crate-root attributes.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; no concrete backend lives
//!   here.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

/// Declarative effect types and runtime for composing async operations.
#[macro_use]
pub mod Template;

pub mod Assembly;

/// Bundler-facing build metadata (the shared define vocabulary).
pub mod Build;

pub mod Effect;

/// Capability-provider trait (dependency injection root).
pub mod Environment;

/// Domain-specific error types (`Error::Common::Enum`) with structured context.
pub mod Error;

/// Shared serialization helpers used across the crate.
pub mod Utility;

// --- Service Contracts (alphabetical) ---

/// Command registration, execution, and lifecycle management service.
pub mod Command;

/// Application configuration (get, inspect, update) service contract.
pub mod Configuration;

/// Custom editor provider for domain-specific editor surfaces.
pub mod CustomEditor;

/// Debug service contract (sessions, breakpoints, DAP messages).
pub mod Debug;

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

/// Output channel management for logging and display surfaces.
pub mod Output;

/// File and text search across workspace files.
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

/// Terminal creation and lifecycle management service.
pub mod Terminal;

/// Test controller provider for running and managing tests.
pub mod Testing;

/// Tree view provider for sidebar tree data sources.
pub mod TreeView;

/// User interface dialogs, messages, quick pick, and input box.
pub mod UserInterface;

/// Webview creation and lifecycle management service.
pub mod Webview;

/// Workspace provider (folders, edits, trust, file opening).
pub mod Workspace;

// --- Transport Layer ---
/// Transport-agnostic communication abstractions (gRPC, IPC, WASM).
pub mod Transport;

// --- Telemetry ---
/// Shared dual-pipe (PostHog + OTLP) emit module. Used by every Rust
/// sidecar (Air, Echo, Rest, Grove, Mist, SideCar). Mountain keeps its
/// own compile-time-baked plugin under `Binary/Build/PostHogPlugin/*`.
pub mod Telemetry;

pub mod Home;

// --- Global DTO Module ---
/// A top-level module that re-exports all Data Transfer Objects (DTOs) from the
/// various service modules for convenient access across the application.
pub mod DTO;
