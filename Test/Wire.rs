//! # Common::Test::Wire: DTO wire-shape regression gates
//!
//! ## Contract
//!
//! - `Acronym::*`: acronym fields serialize under their camelCase wire name
//!   (`uri`, `id`, `url`, `uris`, `type`) and accept the legacy serde-derived
//!   spelling (`uRI`, `iD`, `uRL`, `uRIs`, `kind`) on deserialisation.
//! - `SourceControl::*`: SCM DTOs serialize `rootUri`, `groupId`,
//!   `resourceUri`, `modifiedUri` and `originalUri`, omit absent options, and
//!   accept the legacy `*URI`/`*ID` spellings.
//! - `Notification::*`: message options serialize camelCase, omit `None`
//!   options, keep the historic wire shape unchanged and refuse malformed
//!   `useCustom`/`notificationId` values.
//! - `Session::*`: input-box and quick-pick session controller fields
//!   (`valueSelection`, `busy`, `type`) round-trip, stay additive and refuse
//!   malformed shapes.
//! - Every leaf reuses `TestSupport::RoundTrip` and `TestSupport::Wire`; no DTO
//!   production file carries an inline `#[cfg(test)]` module.
//!
//! ## Limits
//!
//! - Pure in-memory serde tests: no filesystem, transport or host state.
//! - Does not validate opaque `Value` payloads (`iconPath`, `tooltip`,
//!   `resourceUri`, `decorations`, `changes`).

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

/// Acronym fields serialize camelCase and accept legacy spellings.
#[path = "Wire/Acronym.rs"]
pub mod Acronym;

/// Message/notification option wire shapes.
#[path = "Wire/Notification.rs"]
pub mod Notification;

/// Session and quick-pick controller wire shapes.
#[path = "Wire/Session.rs"]
pub mod Session;

/// Source-control DTO wire shapes.
#[path = "Wire/SourceControl.rs"]
pub mod SourceControl;

/// Static validators over the audited DTO sources.
#[path = "Wire/Support.rs"]
mod Support;
