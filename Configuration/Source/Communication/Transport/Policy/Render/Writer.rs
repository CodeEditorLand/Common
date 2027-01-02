//! # Transport::Policy::Render::Writer: shared Rust and TypeScript projection writers
//!
//! ## Contract
//!
//! - `Rust_Literal::Fn`: parses one `Hosted::Code::Literal::Fn` quoted string
//!   into a `syn::LitStr` for `quote!` interpolation.
//! - `RustColumn::Fn`: renders one packed Rust `u32` numeric column as
//!   `quote!` tokens; `u16` columns use the shared `Hosted::Code::Pool` leaf.
//! - `RustEnum::Fn`: renders one generated Rust enum with `All` and `As_Str`
//!   as `quote!` tokens.
//! - `TypeScriptEnum::Fn`: builds the generated TypeScript enum object section
//!   and its paired `(typeof X)[keyof typeof X]` type-alias section through
//!   `Syntactic::TypeScript::Emit::Section`.
//! - `TypeScript_Interface::Fn`: builds one readonly TypeScript interface
//!   section through `Syntactic::TypeScript::Emit::Section`.
//! - `SortedWireOrder::Fn`: returns the indices of a wire list sorted by exact
//!   wire string.
//!
//! ## Limits
//!
//! - Implementation detail of `Render`; no I/O and no public projection
//!   contract.

/// parse one quoted Rust string literal for token interpolation
#[path = "Writer/Rust_Literal.rs"]
pub mod Rust_Literal;

/// render one packed Rust u32 numeric column
#[path = "Writer/RustColumn.rs"]
pub mod RustColumn;

/// render one generated Rust enum with All and As_Str
#[path = "Writer/RustEnum.rs"]
pub mod RustEnum;

/// build one generated TypeScript enum object section and its type-alias section
#[path = "Writer/TypeScriptEnum.rs"]
pub mod TypeScriptEnum;

/// build one readonly TypeScript interface section
#[path = "Writer/TypeScript_Interface.rs"]
pub mod TypeScript_Interface;

/// indices of Wires sorted by exact wire string
#[path = "Writer/SortedWireOrder.rs"]
pub mod SortedWireOrder;
