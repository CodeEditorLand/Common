//! # Common::MIME::Render: pure renderers for the generated Common MIME projections
//!
//! ## Contract
//!
//! - `TypeScript::Fn() -> String`: renders `Element/Common/TypeScript/Generated/MIME.ts`
//!   from `Hosted::MIME::FromExtension::ROWS` through `Syntactic::TypeScript::Emit`.
//! - Pure function of the canonical Hosted table: no I/O, clock, or second row list.
//!
//! ## Limits
//!
//! - Render-only: Common Build owns writing the checked-in projection and stamping its
//!   provenance banner; callers keep their own unknown-extension fallback.

/// TypeScript MIME lookup renderer.
pub mod TypeScript;
