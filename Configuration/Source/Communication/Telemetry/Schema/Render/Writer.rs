//! # Telemetry::Schema::Render::Writer: private Rust and TypeScript projection text writers
//!
//! ## Contract
//!
//! - `Push_Pool::Fn`: appends one `&[&'static str]` pool declaration, one value
//!   per line.
//! - `Push_Column::Fn`: appends one `&[u16]` column declaration, sixteen values
//!   per line.
//! - `Push_TypeScript_Pool::Fn`: appends one TypeScript string-pool
//!   declaration.
//!
//! ## Limits
//!
//! - Implementation detail of `Render`; no I/O and no public projection
//!   contract.

/// append one packed Rust string pool declaration
#[path = "Writer/Push_Pool.rs"]
pub mod Push_Pool;

/// append one packed Rust numeric column declaration
#[path = "Writer/Push_Column.rs"]
pub mod Push_Column;

/// append one TypeScript string pool declaration
#[path = "Writer/Push_TypeScript_Pool.rs"]
pub mod Push_TypeScript_Pool;
