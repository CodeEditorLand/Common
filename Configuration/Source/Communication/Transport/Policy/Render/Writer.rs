//! # Transport::Policy::Render::Writer: shared Rust and TypeScript projection writers
//!
//! ## Contract
//!
//! - `RustColumn::Fn`: appends one packed Rust numeric column, sixteen values
//!   per line.
//! - `RustEnum::Fn`: appends one generated Rust enum with `All` and `As_Str`.
//! - `TypeScriptEnum::Fn`: appends one generated TypeScript enum object and
//!   type alias.
//! - `PoolIndex::Fn`: interns one authored static string into the shared Rust
//!   projection pool.
//! - `SortedWireOrder::Fn`: returns the indices of a wire list sorted by exact
//!   wire string.
//!
//! ## Limits
//!
//! - Implementation detail of `Render`; no I/O and no public projection
//!   contract.

/// append one packed Rust numeric column
#[path = "Writer/RustColumn.rs"]
pub mod RustColumn;

/// append one generated Rust enum with All and As_Str
#[path = "Writer/RustEnum.rs"]
pub mod RustEnum;

/// append one generated TypeScript enum object and type alias
#[path = "Writer/TypeScriptEnum.rs"]
pub mod TypeScriptEnum;

/// intern one authored static string into the shared Rust projection pool
#[path = "Writer/PoolIndex.rs"]
pub mod PoolIndex;

/// indices of Wires sorted by exact wire string
#[path = "Writer/SortedWireOrder.rs"]
pub mod SortedWireOrder;
