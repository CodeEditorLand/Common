//! # Common::ObjectOwnership: the one authored per-object ownership family contract
//!
//! ## Contract
//!
//! - `Table::Rows`: the one authored family table for every owned object family:
//!   status item ids, SCM provider ids/handles, command ids,
//!   webview/terminal/test/debug handles, language provider handles, diagnostic
//!   collections, decoration type keys, task provider handles, comment
//!   controllers, notebook providers and chat providers. Each row names the
//!   family's id shape, registration
//!   policy, disposal policy, owner class, authority, runtime registries, DOM
//!   prefix and DOM attribute.
//! - `Validate::Table`: uniqueness and completeness gate (unique families,
//!   symbols and DOM prefixes, unambiguous prefixes, every family present,
//!   runtime registry rows complete, sample DOM handle round-trips).
//! - `Find::Fn` / `Find::By_Slug`: row lookup by family or slug.
//! - `Dom::{Key, Dom_ID, Parse_Dom_ID, Validate_ID, Validate_Dom_Handle}`:
//!   stable registry key and DOM handle helpers derived from a row.
//! - `Render::{Rust, TypeScript}`: deterministic projections consumed by
//!   `Maintain Codegen ObjectOwnership`; the generated files are
//!   `Element/Common/Configuration/Source/Generated/ObjectOwnership.rs` and
//!   `Element/Common/TypeScript/Generated/ObjectOwnership.ts`.
//! - Runtime enforcement lives in `Hosted::Object::Registry::Registry` (one
//!   owner per object, exclusive/upsert registration, owner-scoped
//!   update/disposal, DOM association conflict and orphan audit); Mountain and
//!   Sky registries call that ledger with the family slug and DOM handle from
//!   this contract.
//!
//! ## Limits
//!
//! - Static contract only: the table does not store payloads or observe the
//!   DOM. Runtime registries remain the payload owners; the ledger records
//!   identity, ownership, lifecycle and DOM association.
//! - The TypeScript projection is a pure contract/helper module; the runtime
//!   TypeScript ledger mirror is `Element/Common/TypeScript/Function/
//!   ObjectOwnershipRegistry.ts`.

#[path = "ObjectOwnership/Disposal.rs"]
pub mod Disposal;

#[path = "ObjectOwnership/Dom.rs"]
pub mod Dom;

#[path = "ObjectOwnership/Family.rs"]
pub mod Family;

#[path = "ObjectOwnership/Find.rs"]
pub mod Find;

#[path = "ObjectOwnership/IDShape.rs"]
pub mod IDShape;

#[path = "ObjectOwnership/OwnerRole.rs"]
pub mod OwnerRole;

#[path = "ObjectOwnership/Project.rs"]
pub mod Project;

#[path = "ObjectOwnership/Registration.rs"]
pub mod Registration;

#[path = "ObjectOwnership/Render.rs"]
pub mod Render;

#[path = "ObjectOwnership/Row.rs"]
pub mod Row;

#[path = "ObjectOwnership/Table.rs"]
pub mod Table;

#[path = "ObjectOwnership/Validate.rs"]
pub mod Validate;

#[cfg(test)]
#[path = "ObjectOwnership/Test.rs"]
mod Test;
