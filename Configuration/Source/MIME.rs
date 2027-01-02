//! # Common::MIME: build-time renderer for the generated Common MIME TypeScript lookup
//!
//! ## Contract
//!
//! - `Render::TypeScript::Fn() -> String`: renders the generated Common bare
//!   extension-to-MIME lookup from the canonical `Hosted::MIME::FromExtension::ROWS`
//!   table through `Syntactic::TypeScript::Emit`; Common Build writes the
//!   checked-in `TypeScript/Generated/MIME.ts` projection (never hand-edit).
//! - `MUST` keep Hosted as the row/provider owner: this module is the build-time
//!   TypeScript emission layer above both Hosted and Syntactic; it defines no
//!   media-type row.
//!
//! ## Limits
//!
//! - Render-only: does not read or write files; Common Build owns output paths,
//!   provenance stamping and write-if-changed.

/// build-time TypeScript renderer for the generated Common MIME lookup
pub mod Render;
