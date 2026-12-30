//! # Common::Provider: the one authored provider-registration family table
//!
//! ## Contract
//!
//! - `Registration`: the authored family rows (`Family`, `Name`, `Key_Kind`,
//!   `Selector`, `Owner`, `Storage`, `Docs`), validation and the pure Rust and
//!   TypeScript renderers for the generated adapters.
//! - The generated adapters are `Common::Generated::ProviderRegistration` and
//!   `Element/Common/TypeScript/Generated/ProviderRegistration/
//!   ProviderRegistration.ts`; both are written by Common's build script from
//!   this table.
//!
//! ## Limits
//!
//! - Declaration router only; `Registration` owns the table and renderers.

#[path = "Provider/Registration.rs"]
pub mod Registration;

#[path = "Provider/Projection.rs"]
pub mod Projection;
