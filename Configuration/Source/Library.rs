//! # Common::Library: the Common crate root and its module declarations
//!
//! ## Contract
//!
//! - Crate root: declares every Common module - `Template`, `Assembly`,
//!   `Build`, `Effect`, `Environment`, `Error`, `Utility`, the service
//!   contracts, `Transport`, `Telemetry`, `Home`, `Agent`, `Probe`, `Profile`,
//!   `Surface`, `DTO`, `Endpoint`, `URI` and `Terminal` - and sets the
//!   crate-root attributes.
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

/// shared bundle resource table, asset graph and host entry owner
pub mod Bundle;

/// service contracts (alphabetical)
pub mod Contract;

/// workspace-facing service contracts
pub mod Workbench;

/// surface-facing service contracts
pub mod Services;

/// crate runtime contracts, build metadata, gates and shared types
pub mod Runtime;

/// domain policy owners: agent, probe, profile, route shell, lifecycle and
/// Tauri config
pub mod Domain;

/// build-time TypeScript renderer for the generated Common MIME lookup
pub mod MIME;

/// the one authored table of fixed network endpoints
pub mod Endpoint;

/// the one authored URI-scheme, authority/path, handler and origin policy
/// registry
pub mod URI;

/// the one authored provider-registration family table and typed broker
/// adapter projections
pub mod Provider;

/// the one authored per-object ownership family contract (status items, SCM
/// providers, commands, webviews, terminals, tests, debug and language
/// providers)
pub mod ObjectOwnership;

/// the one typed terminal-profile, shell, environment, OSC, PTY and
/// persistence registry and its resolution/env-merge owners
pub mod Terminal;

/// the one authored VS Code value-type conversion policy
pub mod Value;

/// generated projections owned by Maintain Codegen
pub mod Generated;

/// typed read model over the derived identifier vocabulary rows
pub mod Vocabulary;

/// canonical Container/Notice domain subjects and aliases over the Carrier core
/// (`Notice<Subject> = Container<Subject>`,
/// `Row`/`Link`/`Facet`/`Channel`/`Placeholder`)
pub mod Notice;

/// Notice supporting closed enums, views and re-exports over the canonical
/// Container/Notice rows
pub mod NoticeSupport;

/// typed reader/projection surface over persisted Container/Carrier knowledge
/// rows
pub mod Knowledge;

/// thin domain namespace for `Notice<SurfaceKind>`: Kind/Pattern/State,
/// Descriptor, Validate, Measurement, Runtime, and folded
/// TypeShape/Facet/Channel/Mapping/Gap/ Project/Operation/Report/Process/
/// Knowledge/Effect modules
pub mod Surface;

/// transport layer and telemetry
pub mod Communication;

/// the one authored product-disable policy owner projected into
/// SurfaceDescriptor DisablePolicy rows
pub mod Disable;

pub use Contract::{
	Authentication,
	Chat,
	Command,
	Comments,
	Configuration,
	CustomEditor,
	Debug,
	Decoration,
	Diagnostic,
	Document,
	ExtensionManagement,
};
pub use Workbench::{
	FileSystem,
	IPC,
	Keybinding,
	LanguageFeature,
	LanguageModel,
	Localization,
	Notebook,
	Output,
	Progress,
	Search,
	Secret,
};
pub use Services::{
	SourceControlManagement,
	StatusBar,
	Storage,
	Synchronization,
	Tasks,
	Testing,
	TreeView,
	URIHandler,
	UserInterface,
	Webview,
	Window,
	Workspace,
};
pub use Runtime::{
	Assembly,
	Boundary,
	Build,
	DTO,
	Effect,
	Environment,
	Error,
	Export,
	Home,
	Utility,
};
pub use Domain::{
	Agent,
	EnvironmentDescriptor,
	LifecyclePhase,
	Probe,
	Profile,
	RouteShell,
	TauriConfig,
};
/// Canonical Type Ontology layer (Carrier::Ontology):
/// metadata/classification inside the Container/Carrier algebra,
/// re-exported at the Common crate root.
pub use Carrier::Ontology;
/// Container/Notice kind definition macros from Carrier.
pub use Carrier::Define_Container_Kind;
pub use Communication::{Telemetry, Transport};
