//! # Common::ObjectOwnership::Table: the derived per-object ownership family table
//!
//! ## Contract
//!
//! - `Rows`: the generated projection of the owned object families derived from
//!   versioned upstream VS Code facts by `Maintain Codegen ObjectOwnership`
//!   (`ObjectOwnershipTable.rs`); the family set is (status item ids,
//!   SCM provider ids/handles, command ids, webview/terminal/test/debug handles,
//!   language provider handles, diagnostics, decorations, tasks, comments,
//!   notebooks and chat). Each row names its id shape, registration
//!   policy, disposal policy, owner class, authority, runtime registries, DOM
//!   prefix and DOM attribute.
//! - The runtime registries named by each row are the existing owners of the
//!   object payloads; the generated Rust and TypeScript projections and the
//!   `object-ownership` validator derive from this table and verify every
//!   runtime registry path and symbol exists.
//! - `MUST` pass `Validate::Table`; duplicate families, symbols or DOM
//!   prefixes, ambiguous prefixes, missing families and missing runtime
//!   registries are refused.
//!
//! ## Limits
//!
//! - Static contract only; runtime object ownership lives in
//!   `Hosted::Object::Registry::Registry` (Rust) and the generated TypeScript
//!   audit helpers plus the TypeScript registry mirror.
//! - The SCM row records the stock renderer contract: Mountain no longer
//!   mirrors SCM provider state (the single-owner closure removed Mountain SCM
//!   replay providers); only the stock MainThreadSCM provider ids and the
//!   native git data side effects remain.

use super::{
	Disposal::Enum as Disposal,
	Family::Enum as Family,
	IDShape::Enum as IDShape,
	OwnerRole::Enum as OwnerRole,
	Registration::Enum as Registration,
	Row::{Row, Runtime_Registry},
};

include!("../Generated/ObjectOwnershipTable.rs");

use super::{
	Disposal::Enum as Disposal,
	Family::Enum as Family,
	IDShape::Enum as IDShape,
	OwnerRole::Enum as OwnerRole,
	Registration::Enum as Registration,
	Row::{Row, Runtime_Registry},
};

