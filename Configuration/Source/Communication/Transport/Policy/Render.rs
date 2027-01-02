//! # Transport::Policy::Render: the pure renderers for the generated Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Rust::Fn(&[String]) -> Result<String, String>`: renders the generated
//!   Rust `Common::Generated::TransportPolicy` projection; a parse failure is
//!   returned as `Err`.
//! - `TypeScript::Fn(&[String]) -> String`: renders the main
//!   `TransportPolicy.ts` channel projection; the `CHANNEL_POLICIES` row mapper
//!   is a typed `Section::Const_Expression` OXC expression and `ResolveChannel`
//!   is a typed `Section::Arrow` OXC block body.
//! - `TypeScriptPolicy::Fn() -> String`: renders the compact
//!   `TransportPolicy/Policy.ts` carrier, envelope-field and coalescing module
//!   with the same typed `Section::Const_Expression` mappers and
//!   `Section::Arrow` resolver bodies.
//! - `TypeScriptConstants::Fn() -> String`: renders the compact
//!   `TransportPolicy/Constants.ts` scalar-constant module.
//! - `Writer`: the shared column, enum, pool and ordering helpers.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; string
//!   literals escape through `Hosted::Escape::Rust::Fn`.

/// render the generated Rust transport-policy projection
#[path = "Render/Rust.rs"]
pub mod Rust;

/// render the generated TypeScript channel projection
#[path = "Render/TypeScript.rs"]
pub mod TypeScript;

/// render the compact generated TypeScript policy module
#[path = "Render/TypeScriptPolicy.rs"]
pub mod TypeScriptPolicy;

/// render the compact generated TypeScript scalar constants module
#[path = "Render/TypeScriptConstants.rs"]
pub mod TypeScriptConstants;

/// shared Rust and TypeScript projection writers
#[path = "Render/Writer.rs"]
mod Writer;
