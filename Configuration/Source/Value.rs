//! # Common::Value: the authored VS Code value-type conversion policy
//!
//! ## Contract
//!
//! - `Converter`: the one authored table binding each upstream VS Code value
//!   type (`Position`, `Range`, `Selection`, `Location`, `TextEdit`,
//!   `Diagnostic`, `MarkdownString`, `NotebookRange`, debug `Thread` and
//!   `StackFrame`) to its Land DTO or wire shape, its field paths and the
//!   numeric-base/severity transforms between them.
//! - `MUST` derive every generated converter from this table and the DTO
//!   contracts; no consumer keeps a second hand-written field map (mechanism:
//!   `Maintain Codegen ValueConverters`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Converter` owns the table,
//!   validation and generated-projection inputs.

#[path = "Value/Converter.rs"]
pub mod Converter;
